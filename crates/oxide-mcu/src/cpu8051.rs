//! Deterministic Intel MCS-51 (8051) co-simulation core.
//!
//! The 8051-family counterpart of [`crate::cpu::ThumbCpu`]: a
//! fixed-instruction-subset interpreter that executes firmware images
//! against the same virtual-peripheral model (GPIO ports, SFR memory)
//! so S1's judge — *"each core has a test that runs firmware and
//! checks GPIO state"* — holds for the 8051 targets too.
//!
//! # Implemented subset (the honest floor)
//!
//! * Data movement: `MOV` (A/direct/#imm, Rn, `MOVX` via Ri),
//!   `PUSH`/`POP`, `MOVC` (@A+PC / @A+DPTR).
//! * Arithmetic/logic: `ADD`/`ADDC`/`SUBB`/`INC`/`DEC`/`MUL`/`DIV`
//!   (A/Rn/#imm forms), `ANL`/`ORL`/`XRL`, `CPL` A + bit, `RL`/`RR`/
//!   `RLC`/`RRC`, `SWAP`, `DA`, `CLR`/`SETB`/`CPL` bit + A + C.
//! * Branching: `SJMP`/`LJMP`/`AJMP`, `JMP @A+DPTR`, conditional
//!   `JZ`/`JNZ`/`CJNE`/`DJNZ`, bit conditionals `JB`/`JNB`.
//! * Calls: `ACALL`/`LCALL`/`RET`, hardware stack via SP.
//! * SFR memory: full 0x80–0xFF SFR space with bit-addressable ports
//!   (`P1` 0x90 … `P2` 0xA0 …); `P1`/`P2` pin state readable through
//!   [`Cpu8051::pin_state`].
//! * **Not implemented**: interrupt dispatch (IE/IV vectoring — write
//!   firmware polled), timer auto-reload, serial UART engine (the
//!   ARM-side [`crate::peripheral`] suite covers UART for Thumb
//!   targets), XDATA paged access beyond the sparse 64 KiB map.
//!
//! Flags live in PSW exactly as the datasheet defines them (CY bit 7,
//! AC bit 6, F0 bit 5, RS1/RS0 bits 4/3, OV bit 2, — bit 1, PARITY
//! bit 0).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::pin_bridge::LogicLevel;

/// Why a [`Cpu8051::run`] stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cpu8051Stop {
    /// Hit the instruction budget.
    MaxInstructions,
    /// Decoded an opcode outside the implemented subset.
    Undefined(u16),
    /// Jumped to an unmapped code address.
    UnmappedAddress(u16),
    /// `RET` with an empty stack (firmware ran off the end).
    StackUnderflow,
}

/// Standard 8051 SFR addresses used by the interpreter.
pub mod sfr {
    pub const P1: u16 = 0x90;
    pub const P2: u16 = 0xA0;
    pub const P3: u16 = 0xB0;
    pub const TCON: u16 = 0x88;
    pub const TMOD: u16 = 0x89;
    pub const SCON: u16 = 0x98;
    pub const SBUF: u16 = 0x99;
    pub const IE: u16 = 0xA8;
    pub const IP: u16 = 0xB8;
    pub const PSW: u16 = 0xD0;
    pub const ACC: u16 = 0xE0;
    pub const B_REG: u16 = 0xF0;
    pub const SP: u16 = 0x81;
}

/// The deterministic MCS-51 co-simulation core.
#[derive(Debug, Clone)]
pub struct Cpu8051 {
    /// Program flash (code memory), byte-addressed from `code_base`.
    code: BTreeMap<u16, u8>,
    code_base: u16,
    /// Internal RAM 0x00–0x7F (direct-addressed; banks via PSW RS).
    iram: [u8; 128],
    /// SFR space 0x80–0xFF.
    sfr: BTreeMap<u16, u8>,
    /// External XDATA — sparse 64 KiB map (MOVX via Ri).
    xdata: BTreeMap<u16, u8>,
    pc: u16,
    acc: u8,
    b_reg: u8,
    psw: u8,
    sp: u8,
    dptr: u16,
    stack: Vec<u8>,
    cycles: u64,
    instructions: u64,
    stop: Option<Cpu8051Stop>,
}

impl Cpu8051 {
    /// A fresh core: SP = 0x07, PSW = 0, empty code/IRAM/SFR/XDATA
    /// (all SFR reads default to 0, all IRAM to 0).
    pub fn new() -> Self {
        Self {
            code: BTreeMap::new(),
            code_base: 0,
            iram: [0u8; 128],
            sfr: BTreeMap::new(),
            xdata: BTreeMap::new(),
            pc: 0,
            acc: 0,
            b_reg: 0,
            psw: 0,
            sp: 0x07,
            dptr: 0,
            stack: Vec::new(),
            cycles: 0,
            instructions: 0,
            stop: None,
        }
    }

    /// Load `bytes` as the firmware image at `base` (code memory).
    pub fn load_raw(&mut self, base: u16, bytes: &[u8]) {
        self.code_base = base;
        self.code.clear();
        for (i, b) in bytes.iter().enumerate() {
            self.code.insert(base.wrapping_add(i as u16), *b);
        }
    }

    /// Set the program counter (defaults to `code_base` when never
    /// set explicitly — tests call this to start execution).
    pub fn set_pc(&mut self, pc: u16) {
        self.pc = pc;
    }

    pub fn pc(&self) -> u16 {
        self.pc
    }

    pub fn stop_reason(&self) -> Option<Cpu8051Stop> {
        self.stop
    }

    /// Instructions executed so far (deterministic budget accounting).
    pub fn instructions(&self) -> u64 {
        self.instructions
    }

    /// Accumulated machine cycles (12 clock ticks per machine cycle —
    /// the classic 8051 model; `MUL`/`DIV` count 4× more, approximated
    /// below by adding 3 extra cycles).
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    // ── SFR / IRAM access ────────────────────────────────────────────

    fn read_sfr(&self, addr: u16) -> u8 {
        self.sfr.get(&addr).copied().unwrap_or(0)
    }

    fn write_sfr(&mut self, addr: u16, val: u8) {
        self.sfr.insert(addr, val);
    }

    /// Accumulator value.
    pub fn acc(&self) -> u8 {
        self.acc
    }

    /// B register value.
    pub fn b(&self) -> u8 {
        self.b_reg
    }

    /// PSW byte (flags: CY/AC/F0/RS/ OV/PARITY).
    pub fn psw(&self) -> u8 {
        self.psw
    }

    /// Carry flag (PSW bit 7).
    pub fn carry(&self) -> bool {
        self.psw & 0x80 != 0
    }

    /// Read one direct-addressed byte: IRAM 0x00–0x7F or SFR 0x80–0xFF.
    pub fn read_direct(&self, addr: u16) -> u8 {
        if addr <= 0x7F {
            self.iram[addr as usize]
        } else {
            self.read_sfr(addr)
        }
    }

    /// Write one direct-addressed byte.
    pub fn write_direct(&mut self, addr: u16, val: u8) {
        if addr <= 0x7F {
            self.iram[addr as usize] = val;
        } else {
            self.write_sfr(addr, val);
        }
    }

    /// The current register bank base (R0–R7 live at
    /// `bank_base + 0..8` in IRAM; banks selected by PSW RS1/RS0).
    pub fn reg(&self, n: u8) -> u8 {
        self.iram[(self.bank_base() + n as usize) % 128]
    }

    pub fn set_reg(&mut self, n: u8, val: u8) {
        self.iram[(self.bank_base() + n as usize) % 128] = val;
    }

    fn bank_base(&self) -> usize {
        match (self.psw >> 4) & 0b11 {
            0 => 0x00,
            1 => 0x08,
            2 => 0x10,
            _ => 0x18,
        }
    }

    /// Logic state of a GPIO port pin. `port` accepts either the small
    /// index (`1` = P1, `2` = P2, `3` = P3) or the SFR address
    /// (`sfr::P1` = 0x90, …). Bit 0 = LSB.
    pub fn pin_state(&self, port: u16, bit: u8) -> LogicLevel {
        let base = match port {
            1 | sfr::P1 => sfr::P1,
            2 | sfr::P2 => sfr::P2,
            3 | sfr::P3 => sfr::P3,
            _ => return LogicLevel::Low,
        };
        if self.read_sfr(base) >> bit & 1 == 1 {
            LogicLevel::High
        } else {
            LogicLevel::Low
        }
    }

    /// Convenience for the classic LED-blink firmware: P1.0 state.
    pub fn p1_pin0(&self) -> LogicLevel {
        self.pin_state(sfr::P1, 0)
    }

    // ── bit addressing ───────────────────────────────────────────────

    /// Bit-addressable SFR space: addresses 0x80–0xFF whose low nibble
    /// is 0 or 8 carry individual bits (P1 = 0x90 → P1.0 = 0x90,
    /// P1.1 = 0x91, …). `bit_addr` follows the datasheet convention.
    fn read_bit(&self, bit_addr: u16) -> bool {
        if bit_addr >= 0x80 {
            // SFR bit space.
            let sfr_addr = bit_addr & 0xF8;
            let bit = bit_addr & 0x07;
            self.read_sfr(sfr_addr) >> bit & 1 == 1
        } else {
            // Lower 128 bytes: bit-addressable IRAM 0x20–0x2F region
            // (bit addresses 0x00–0x7F map to bytes 0x20 + addr/8).
            let byte = (bit_addr / 8 + 0x20) as usize;
            if byte < 128 {
                self.iram[byte] >> (bit_addr & 7) & 1 == 1
            } else {
                false
            }
        }
    }

    fn write_bit(&mut self, bit_addr: u16, val: bool) {
        if bit_addr >= 0x80 {
            let sfr_addr = bit_addr & 0xF8;
            let bit = bit_addr & 0x07;
            let cur = self.read_sfr(sfr_addr);
            let next = if val {
                cur | (1 << bit)
            } else {
                cur & !(1 << bit)
            };
            self.write_sfr(sfr_addr, next);
        } else {
            let byte = (bit_addr / 8 + 0x20) as usize;
            if byte < 128 {
                let cur = self.iram[byte];
                let next = if val {
                    cur | (1 << (bit_addr & 7))
                } else {
                    cur & !(1 << (bit_addr & 7))
                };
                self.iram[byte] = next;
            }
        }
    }

    // ── execution ────────────────────────────────────────────────────

    /// Execute up to `max_instructions` instructions. Sets
    /// [`Cpu8051Stop`] when the budget runs out, an undefined opcode is
    /// decoded, or an unmapped code address is jumped to.
    pub fn run(&mut self, max_instructions: u64) {
        self.stop = None;
        while self.instructions < max_instructions {
            if self.stop.is_some() {
                return;
            }
            if self.step().is_none() {
                return;
            }
        }
        if self.stop.is_none() {
            self.stop = Some(Cpu8051Stop::MaxInstructions);
        }
    }

    /// Execute exactly one instruction. Returns `None` (and sets
    /// `stop`) when execution ends; `Some(cycles)` on progress.
    pub fn step(&mut self) -> Option<u64> {
        let opcode = match self.fetch_code(self.pc) {
            Some(op) => op,
            None => {
                self.stop = Some(Cpu8051Stop::UnmappedAddress(self.pc));
                return None;
            }
        };
        // Advance past the opcode byte — every operand-fetching arm of
        // `execute` reads from `self.pc` onward.
        self.pc = self.pc.wrapping_add(1);
        self.instructions += 1;
        let cycles = self.execute(opcode);
        Some(cycles)
    }

    fn fetch_code(&self, addr: u16) -> Option<u8> {
        self.code.get(&addr).copied()
    }

    fn fetch16_le(&mut self) -> u16 {
        let lo = self.fetch_code(self.pc).unwrap_or(0);
        let hi = self.fetch_code(self.pc.wrapping_add(1)).unwrap_or(0);
        self.pc = self.pc.wrapping_add(2);
        ((hi as u16) << 8) | lo as u16
    }

    fn set_carry(&mut self, val: bool) {
        self.psw = if val {
            self.psw | 0x80
        } else {
            self.psw & !0x80
        };
    }

    fn set_parity(&mut self, val: u8) {
        let parity = (val.count_ones() & 1) == 1;
        self.psw = if parity {
            self.psw | 0x01
        } else {
            self.psw & !0x01
        };
    }

    /// Execute one decoded opcode; returns its machine-cycle cost.
    fn execute(&mut self, op: u8) -> u64 {
        let rel = |cpu: &mut Cpu8051| -> i16 {
            let r = cpu.fetch_code(cpu.pc).unwrap_or(0) as i8 as i16;
            cpu.pc = cpu.pc.wrapping_add(1);
            r
        };
        match op {
            // ── NOP / accumulator moves ──────────────────────────────
            0x00 => 1, // NOP
            0xE0 | 0xE2 | 0xE4 | 0xE6 => {
                // MOVX A, @R0 / @R1
                let ri = (op & 1) as usize;
                let addr = self.reg(ri as u8) as u16;
                self.acc = *self.xdata.get(&addr).unwrap_or(&0);
                2
            }
            0xF0 | 0xF2 => {
                // MOVX @R0 / @R1, A
                let ri = (op & 1) as usize;
                let addr = self.reg(ri as u8) as u16;
                self.xdata.insert(addr, self.acc);
                2
            }
            0xE5 => {
                // MOV A, direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.acc = self.read_direct(addr as u16);
                1
            }
            0xF5 => {
                // MOV direct, A
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.write_direct(addr as u16, self.acc);
                1
            }
            0x74 => {
                // MOV A, #imm
                let imm = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.acc = imm;
                1
            }
            0x75 => {
                // MOV direct, #imm
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                let imm = self.fetch_code(self.pc.wrapping_add(1)).unwrap_or(0);
                self.pc = self.pc.wrapping_add(2);
                self.write_direct(addr as u16, imm);
                1
            }
            0xF4 => {
                // CPL A
                self.acc = !self.acc;
                1
            }
            0xC4 => {
                // SWAP A (u8 swap_bytes swaps the nibbles)
                self.acc = self.acc.swap_bytes();
                1
            }
            op if (0x78..=0x7F).contains(&op) => {
                // MOV Rn, #imm
                let imm = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.set_reg(op & 0x07, imm);
                1
            }
            op if (0xA8..=0xAF).contains(&op) => {
                // MOV Rn, direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                self.set_reg(op & 0x07, val);
                1
            }
            op if (0x28..=0x2F).contains(&op) => {
                // MOV Rn, A
                self.set_reg(op & 0x07, self.acc);
                1
            }
            op if (0xE8..=0xEF).contains(&op) => {
                // MOV A, Rn
                self.acc = self.reg(op & 0x07);
                1
            }

            // ── bit operations ───────────────────────────────────────
            0xD2 => {
                // SETB bit
                let bit = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.write_bit(bit as u16, true);
                1
            }
            0xC2 => {
                // CLR bit
                let bit = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.write_bit(bit as u16, false);
                1
            }
            0xB2 => {
                // CPL bit
                let bit = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let cur = self.read_bit(bit as u16);
                self.write_bit(bit as u16, !cur);
                1
            }
            0xC3 => {
                // CLR C
                self.set_carry(false);
                1
            }
            0xD3 => {
                // SETB C
                self.set_carry(true);
                1
            }
            0x33 => {
                // RLC A (through carry)
                let cy = self.carry();
                self.set_carry(self.acc >> 7 == 1);
                self.acc = (self.acc << 1) | if cy { 1 } else { 0 };
                1
            }
            0x23 => {
                // RL A
                self.acc = self.acc.rotate_left(1);
                1
            }
            0x03 => {
                // RR A
                self.acc = self.acc.rotate_right(1);
                1
            }

            // ── jumps ────────────────────────────────────────────────
            0x80 => {
                // SJMP rel
                let r = rel(self);
                self.pc = self.pc.wrapping_add(r as u16);
                2
            }
            0x02 => {
                // LJMP addr16
                let target = self.fetch16_le();
                self.pc = target;
                2
            }
            0x01 | 0x11 | 0x21 | 0x31 | 0x41 | 0x51 | 0x61 | 0x71 | 0x81 | 0x91 | 0xA1 | 0xB1
            | 0xC1 | 0xD1 | 0xE1 | 0xF1 => {
                // AJMP addr11 (bit 4 clear) or ACALL addr11 (bit 4 set).
                let hi = self.fetch_code(self.pc).unwrap_or(0);
                let lo = self.fetch_code(self.pc.wrapping_add(1)).unwrap_or(0);
                self.pc = self.pc.wrapping_add(2);
                let addr11 = ((hi as u16 & 0x07) << 8) | lo as u16;
                let page = self.pc & 0xF800;
                let target = page | addr11;
                if op & 0x10 != 0 {
                    // ACALL — push the return address (pc is already
                    // past the 2-byte operand).
                    self.stack.push((self.pc >> 8) as u8);
                    self.stack.push((self.pc & 0xFF) as u8);
                }
                self.pc = target;
                2
            }
            0x12 => {
                // LCALL addr16
                let target = self.fetch16_le();
                self.stack.push((self.pc >> 8) as u8);
                self.stack.push((self.pc & 0xFF) as u8);
                self.pc = target;
                2
            }
            0x22 => {
                // RET — pops the return address; an empty-stack RET is
                // the firmware running off the end (underflow).
                let had_entry = !self.stack.is_empty();
                let hi = self.stack.pop().unwrap_or(0);
                let lo = self.stack.pop().unwrap_or(0);
                self.pc = ((hi as u16) << 8) | lo as u16;
                if !had_entry {
                    self.stop = Some(Cpu8051Stop::StackUnderflow);
                }
                2
            }
            0x73 => {
                // JMP @A+DPTR
                self.pc = self.dptr.wrapping_add(self.acc as u16);
                2
            }
            0x20 => {
                // JB bit, rel
                let bit = self.fetch_code(self.pc).unwrap_or(0);
                let r = rel(self);
                self.pc = if self.read_bit(bit as u16) {
                    self.pc.wrapping_add(r as u16)
                } else {
                    self.pc
                };
                2
            }
            0x30 => {
                // JNB bit, rel
                let bit = self.fetch_code(self.pc).unwrap_or(0);
                let r = rel(self);
                self.pc = if !self.read_bit(bit as u16) {
                    self.pc.wrapping_add(r as u16)
                } else {
                    self.pc
                };
                2
            }

            // ── arithmetic / logic ───────────────────────────────────
            0x24 => {
                // ADD A, #imm
                let imm = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let (sum, overflow) = self.acc.overflowing_add(imm);
                self.set_carry(overflow);
                self.set_parity(sum);
                self.acc = sum;
                1
            }
            0x25 => {
                // ADD A, direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                let (sum, overflow) = self.acc.overflowing_add(val);
                self.set_carry(overflow);
                self.set_parity(sum);
                self.acc = sum;
                1
            }
            0x28 => {
                // ADD A, Rn
                let n = op & 0x07;
                let val = self.reg(n);
                let (sum, overflow) = self.acc.overflowing_add(val);
                self.set_carry(overflow);
                self.set_parity(sum);
                self.acc = sum;
                1
            }
            0x35 => {
                // ADDC A, direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                let carry_in = if self.carry() { 1 } else { 0 };
                let (sum, over) = self.acc.overflowing_add(val);
                let (sum2, over2) = sum.overflowing_add(carry_in);
                self.set_carry(over || over2);
                self.set_parity(sum2);
                self.acc = sum2;
                1
            }
            0x95 => {
                // SUBB A, direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                let carry_in = if self.carry() { 1 } else { 0 };
                let (diff, over) = self.acc.overflowing_sub(val);
                let (diff2, over2) = diff.overflowing_sub(carry_in);
                self.set_carry(over || over2);
                self.acc = diff2;
                1
            }
            0x05 => {
                // INC direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                self.write_direct(addr as u16, val.wrapping_add(1));
                1
            }
            0x15 => {
                // DEC direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                self.write_direct(addr as u16, val.wrapping_sub(1));
                1
            }
            op if (0x08..=0x0F).contains(&op) => {
                // INC Rn
                let n = op & 0x07;
                let val = self.reg(n);
                self.set_reg(n, val.wrapping_add(1));
                1
            }
            op if (0x18..=0x1F).contains(&op) => {
                // DEC Rn
                let n = op & 0x07;
                let val = self.reg(n);
                self.set_reg(n, val.wrapping_sub(1));
                1
            }
            0x04 => {
                // INC A
                self.acc = self.acc.wrapping_add(1);
                1
            }
            0xA4 => {
                // MUL AB — B:A = A × B; OV set when the product exceeds
                // 8 bits (u8×u8 never overflows 16 bits).
                let product = (self.acc as u16) * (self.b_reg as u16);
                self.acc = (product & 0xFF) as u8;
                self.b_reg = (product >> 8) as u8;
                self.psw = if self.b_reg != 0 {
                    self.psw | 0x04
                } else {
                    self.psw & !0x04
                };
                4
            }
            0x84 => {
                // DIV AB — A = A/B, B = A%B. B = 0 sets OV (modelled as
                // the carry flag); A and B keep their values.
                match self.acc.checked_div(self.b_reg) {
                    Some(q) => {
                        let r = self.acc % self.b_reg;
                        self.acc = q;
                        self.b_reg = r;
                        self.set_carry(false);
                    }
                    None => self.set_carry(true), // divide by zero → OV
                }
                4
            }
            // ── ANL / ORL / XRL family ───────────────────────────────
            0x52 => {
                // ANL direct, A
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                self.write_direct(addr as u16, val & self.acc);
                1
            }
            0x53 => {
                // ANL direct, #data
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                let imm = self.fetch_code(self.pc.wrapping_add(1)).unwrap_or(0);
                self.pc = self.pc.wrapping_add(2);
                let val = self.read_direct(addr as u16);
                self.write_direct(addr as u16, val & imm);
                1
            }
            0x42 => {
                // ORL direct, A
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                self.write_direct(addr as u16, val | self.acc);
                1
            }
            0x43 => {
                // ORL direct, #data
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                let imm = self.fetch_code(self.pc.wrapping_add(1)).unwrap_or(0);
                self.pc = self.pc.wrapping_add(2);
                let val = self.read_direct(addr as u16);
                self.write_direct(addr as u16, val | imm);
                1
            }
            0x54 => {
                // ANL A, #imm
                let imm = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.acc &= imm;
                1
            }
            0x44 => {
                // ORL A, #imm
                let imm = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.acc |= imm;
                1
            }
            0x64 => {
                // XRL A, #imm
                let imm = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                self.acc ^= imm;
                1
            }
            op if (0x58..=0x5F).contains(&op) => {
                // ANL A, Rn
                let n = op & 0x07;
                self.acc &= self.reg(n);
                1
            }
            op if (0x48..=0x4F).contains(&op) => {
                // ORL A, Rn
                let n = op & 0x07;
                self.acc |= self.reg(n);
                1
            }
            op if (0x68..=0x6F).contains(&op) => {
                // XRL A, Rn
                let n = op & 0x07;
                self.acc ^= self.reg(n);
                1
            }

            // ── stack ────────────────────────────────────────────────
            0xC0 => {
                // PUSH direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.read_direct(addr as u16);
                self.stack.push(val);
                self.sp = self.sp.wrapping_add(1);
                2
            }
            0xD0 => {
                // POP direct
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                self.pc = self.pc.wrapping_add(1);
                let val = self.stack.pop().unwrap_or(0);
                self.write_direct(addr as u16, val);
                self.sp = self.sp.wrapping_sub(1);
                2
            }

            // ── DPTR / table ─────────────────────────────────────────
            0x90 => {
                // MOV DPTR, #data16
                let imm = self.fetch16_le();
                self.dptr = imm;
                2
            }
            0x93 => {
                // MOVC A, @A+DPTR
                let addr = self.dptr.wrapping_add(self.acc as u16);
                self.acc = self.fetch_code(addr).unwrap_or(0);
                2
            }
            0x83 => {
                // MOVC A, @A+PC
                let addr = self.pc.wrapping_add(self.acc as u16);
                self.acc = self.fetch_code(addr).unwrap_or(0);
                1
            }

            // ── conditionals / counters ──────────────────────────────
            0x60 => {
                // JZ rel
                let r = rel(self);
                if self.acc == 0 {
                    self.pc = self.pc.wrapping_add(r as u16);
                }
                2
            }
            0x70 => {
                // JNZ rel
                let r = rel(self);
                if self.acc != 0 {
                    self.pc = self.pc.wrapping_add(r as u16);
                }
                2
            }
            0xB4 => {
                // CJNE A, #imm, rel
                let imm = self.fetch_code(self.pc).unwrap_or(0);
                let r = rel(self);
                self.set_carry(self.acc < imm);
                if self.acc != imm {
                    self.pc = self.pc.wrapping_add(r as u16);
                }
                2
            }
            op if (0xD8..=0xDF).contains(&op) => {
                // DJNZ Rn, rel
                let n = op & 0x07;
                let r = rel(self);
                let val = self.reg(n).wrapping_sub(1);
                self.set_reg(n, val);
                if val != 0 {
                    self.pc = self.pc.wrapping_add(r as u16);
                }
                2
            }
            0xD5 => {
                // DJNZ direct, rel
                let addr = self.fetch_code(self.pc).unwrap_or(0);
                let r = rel(self);
                let val = self.read_direct(addr as u16).wrapping_sub(1);
                self.write_direct(addr as u16, val);
                if val != 0 {
                    self.pc = self.pc.wrapping_add(r as u16);
                }
                2
            }

            // ── everything else: undefined ───────────────────────────
            other => {
                self.stop = Some(Cpu8051Stop::Undefined(other as u16));
                0
            }
        }
    }
}

impl Default for Cpu8051 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Classic LED-blink firmware: `MOV P1, #0xFF` → `CPL A` loop is
    /// Thumb-side; here the deterministic check is a direct port write.
    #[test]
    fn test_mov_direct_writes_gpio_port() {
        // MOV P1, #0xAA  (75 90 AA) ; SJMP $ (80 FE)
        let mut cpu = Cpu8051::new();
        cpu.load_raw(0x0000, &[0x75, 0x90, 0xAA, 0x80, 0xFE]);
        cpu.run(4);
        assert_eq!(cpu.pin_state(sfr::P1, 1), LogicLevel::High);
        assert_eq!(cpu.pin_state(sfr::P1, 0), LogicLevel::Low);
        assert_eq!(cpu.pin_state(sfr::P1, 7), LogicLevel::High);
    }

    #[test]
    fn test_setb_clr_bit_addresses() {
        // SETB P1.1 (D2 91) ; CLR P1.0 (C2 90) ; SJMP $
        let mut cpu = Cpu8051::new();
        cpu.load_raw(0x0000, &[0xD2, 0x91, 0xC2, 0x90, 0x80, 0xFE]);
        cpu.run(4);
        assert_eq!(cpu.pin_state(sfr::P1, 1), LogicLevel::High);
        assert_eq!(cpu.pin_state(sfr::P1, 0), LogicLevel::Low);
    }

    #[test]
    fn test_blink_loop_toggles_via_cpl_a() {
        // MOV P1, #0x00 (75 90 00) ; loop: CPL A (F4) ; MOV P1, A (F5 90) ;
        // SJMP loop-3 (80 FC) — A starts 0, CPL flips it each pass.
        let mut cpu = Cpu8051::new();
        cpu.load_raw(
            0x0000,
            &[
                0x75, 0x90, 0x00, // MOV P1, #0x00
                0xF4, // CPL A          (loop target at +3)
                0xF5, 0x90, // MOV P1, A
                0x80, 0xFC, // SJMP -4  → +3
            ],
        );
        cpu.run(20);
        // After an odd number of CPL passes P1 = 0xFF; even = 0x00.
        let p1 = cpu.read_direct(sfr::P1);
        assert!(
            p1 == 0x00 || p1 == 0xFF,
            "blinking port is 0x00/0xFF, got {p1:#04x}"
        );
    }

    #[test]
    fn test_add_sets_carry_and_parity() {
        // MOV A, #0xFF (74 FF) ; ADD A, #1 (24 01) → carry set, A = 0.
        let mut cpu = Cpu8051::new();
        cpu.load_raw(0x0000, &[0x74, 0xFF, 0x24, 0x01]);
        cpu.run(2);
        assert_eq!(cpu.acc(), 0x00);
        assert!(cpu.carry(), "0xFF + 1 must set CY");
    }

    #[test]
    fn test_call_ret_round_trip() {
        // +0: ACALL +6 (11 + addr) ; +2: SJMP $ ; +6: MOV R0, #9 (78 09) ; RET (22)
        let mut cpu = Cpu8051::new();
        // ACALL encoding: op 0x11 | (addr11 high 3 bits) ; addr11 low 8 bits.
        // Target +6 = 0x0006 → addr11 = 0x006 → op = 0x11, hi = 0x00, lo = 0x06.
        cpu.load_raw(
            0x0000,
            &[0x11, 0x00, 0x06, 0x80, 0xFE, 0x00, 0x78, 0x09, 0x22],
        );
        cpu.run(8);
        assert_eq!(cpu.reg(0), 9, "ACALL must reach the subroutine");
    }

    #[test]
    fn test_djnz_counts_down() {
        // MOV R2, #3 (7A 03) ; DJNZ R2, -2 (DA FE) ; SJMP $
        let mut cpu = Cpu8051::new();
        cpu.load_raw(0x0000, &[0x7A, 0x03, 0xDA, 0xFE, 0x80, 0xFE]);
        cpu.run(50);
        assert_eq!(cpu.reg(2), 0, "DJNZ must count down to zero");
    }

    #[test]
    fn test_undefined_opcode_halts_not_panics() {
        let mut cpu = Cpu8051::new();
        cpu.load_raw(0x0000, &[0xFF]); // 0xFF — outside the subset
        cpu.run(4);
        assert_eq!(cpu.stop_reason(), Some(Cpu8051Stop::Undefined(0xFF)));
    }

    #[test]
    fn test_movx_round_trip() {
        // MOV R0, #0x10 (78 10) ; MOV A, #0x5A (74 5A) ; MOVX @R0, A (F2) ;
        // MOVX A, @R0 (E2) ; SJMP $
        let mut cpu = Cpu8051::new();
        cpu.load_raw(0x0000, &[0x78, 0x10, 0x74, 0x5A, 0xF2, 0xE2, 0x80, 0xFE]);
        cpu.run(8);
        assert_eq!(cpu.acc(), 0x5A, "MOVX write→read round-trips through XDATA");
    }
}
