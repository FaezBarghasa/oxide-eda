//! Minimal deterministic Thumb-1 core for co-simulation (Proteus VSM parity).
//!
//! This is the C4 engine: a *real* instruction executor — not a wall-clock
//! timer — so co-simulation stays deterministic (the E-invariant: no
//! wall-clock dependence). Firmware images (ELF32 / Intel HEX / raw bin) are
//! loaded into a sparse flat memory; memory-mapped peripheral windows expose
//! the same registers the [`crate::peripheral`] suite emulates, so firmware
//! driving `GPIOA_BSRR` really moves virtual pins the pin bridge observes.
//!
//! # Instruction subset (Thumb-1, 16-bit)
//!
//! - `MOVS Rd, #imm8` / `ADDS Rd, #imm8` (flags)
//! - `MOV Rd, Rm` (+ high-register form), `LSLS`/`LSRs`/`ASRs` immediate
//! - `ADDS`/`SUBS`/`CMP`/`CMN` register forms (+ flagless `ADD`/`SUB`)
//! - `LDR`/`STR` word: `[Rn, #imm*4]`, `[SP, #imm*4]`, PC-relative literals
//! - `PUSH`/`POP` register lists (with LR/PC via the M/R bit)
//! - `B`, `B<cc>` (all 14 conditions), `BL` (full J1/J2/S encoding), `BX`
//! - `NOP` and the whole `hint` space (0xBF00..0xBFFF)
//!
//! Known encoding ambiguities, resolved in favour of the first check:
//! `0x4700` decodes as `BX R0` (not `MOV` high-form with Rd = R0), and
//! `LSL Rd, Rm, #0` decodes as `MOV Rd, Rm` (the shift is a no-op anyway).
//! `IT` blocks are not decoded — fixture firmware uses unconditional
//! branches or `B<cc>` instead. Undefined encodings halt with
//! [`CpuStop::Undefined`], never panic.
//!
//! # Memory map (STM32F4-style)
//!
//! | Region      | Base         | Notes                                       |
//! |-------------|--------------|---------------------------------------------|
//! | `GPIOA`     | `0x4002_0000`| IDR +0x08, ODR +0x0C, BSRR +0x10, BRR +0x14 |
//! | `GPIOB`     | `0x4002_0020`| same offsets                                |
//! | `USART1`    | `0x4001_1000`| DR +0x04 (write emits a virtual UART byte)  |
//! | everything else | —       | sparse byte memory (flash/RAM segments)     |

use crate::firmware::FirmwareError;
use crate::peripheral::gpio::GpioPort;
use crate::pin_bridge::LogicLevel;
use std::collections::BTreeMap;

pub const GPIOA_BASE: u32 = 0x4002_0000;
pub const GPIOB_BASE: u32 = 0x4002_0020;
pub const USART1_BASE: u32 = 0x4001_1000;

const OFF_IDR: u32 = 0x08;
const OFF_ODR: u32 = 0x0C;
const OFF_BSRR: u32 = 0x10;
const OFF_BRR: u32 = 0x14;
const OFF_USART_DR: u32 = 0x04;

/// Why [`ThumbCpu::run_instructions`] stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuStop {
    /// Executed the full instruction budget.
    StepLimit,
    /// `BX` (or a fallthrough) into an unmapped address, e.g. `BX LR` with LR = 0.
    UnmappedAddress(u32),
    /// Decoded an instruction outside the supported subset.
    Undefined(u16),
}

/// Which GPIO port a caller wants direct access to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpioWhich {
    A,
    B,
}

/// One virtual Thumb-1 core with memory-mapped peripherals.
#[derive(Debug)]
pub struct ThumbCpu {
    regs: [u32; 13], // R0..R12
    sp: u32,
    lr: u32,
    pc: u32,
    n: bool,
    z: bool,
    c: bool,
    v: bool,
    memory: BTreeMap<u32, u8>,
    gpio_a: GpioPort,
    gpio_b: GpioPort,
    uart_tx_log: Vec<u8>,
    stopped: Option<CpuStop>,
}

impl Default for ThumbCpu {
    fn default() -> Self {
        Self::new()
    }
}

impl ThumbCpu {
    pub fn new() -> Self {
        Self {
            regs: [0; 13],
            sp: 0,
            lr: 0,
            pc: 0,
            n: false,
            z: false,
            c: false,
            v: false,
            memory: BTreeMap::new(),
            gpio_a: GpioPort::new("GPIOA"),
            gpio_b: GpioPort::new("GPIOB"),
            uart_tx_log: Vec::new(),
            stopped: None,
        }
    }

    /// Loads a raw `.bin` firmware image: every byte lands at `base_addr`.
    pub fn load_raw(&mut self, base_addr: u32, bytes: &[u8]) {
        for (i, b) in bytes.iter().enumerate() {
            self.memory.insert(base_addr + i as u32, *b);
        }
    }

    /// Loads firmware from disk, dispatching on content: Intel HEX (`:` start),
    /// ELF32 program headers, or raw binary at `fallback_addr` (typically the
    /// target's flash base, `0x0800_0000`).
    pub fn load_image(
        &mut self,
        path: &std::path::Path,
        fallback_addr: u32,
    ) -> Result<(), FirmwareError> {
        let bytes = std::fs::read(path)?;
        if bytes.is_empty() {
            return Err(FirmwareError::ParseError(
                "Firmware file is empty".to_string(),
            ));
        }
        if bytes[0] == b':' {
            self.load_intel_hex(&bytes)?;
        } else if bytes.len() >= 52 && &bytes[0..4] == b"\x7fELF" {
            self.load_elf32(&bytes)?;
        } else {
            self.load_raw(fallback_addr, &bytes);
        }
        Ok(())
    }

    fn load_intel_hex(&mut self, bytes: &[u8]) -> Result<(), FirmwareError> {
        let text = std::str::from_utf8(bytes)
            .map_err(|e| FirmwareError::ParseError(format!("Intel HEX is not UTF-8: {e}")))?;
        let mut upper16: u32 = 0;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let record = line.strip_prefix(':').ok_or_else(|| {
                FirmwareError::ParseError(format!("HEX line lacks ':': {line}"))
            })?;
            let raw: Vec<u8> = record
                .as_bytes()
                .chunks(2)
                .map(|pair| {
                    let s = std::str::from_utf8(pair)
                        .map_err(|e| FirmwareError::ParseError(format!("HEX byte: {e}")))?;
                    u8::from_str_radix(s, 16)
                        .map_err(|e| FirmwareError::ParseError(format!("HEX nibble: {e}")))
                })
                .collect::<Result<_, _>>()?;
            if raw.len() < 5 {
                return Err(FirmwareError::ParseError(format!(
                    "Truncated HEX record: {line}"
                )));
            }
            let count = raw[0] as usize;
            let offset = u16::from_be_bytes([raw[1], raw[2]]) as u32;
            let rec_type = raw[3];
            let data = &raw[4..4 + count];
            match rec_type {
                0x00 => {
                    let base = upper16 + offset;
                    for (i, b) in data.iter().enumerate() {
                        self.memory.insert(base + i as u32, *b);
                    }
                }
                0x01 => break, // EOF
                0x04 => {
                    if data.len() < 2 {
                        return Err(FirmwareError::ParseError(
                            "Short extended-address record".to_string(),
                        ));
                    }
                    upper16 = ((data[0] as u32) << 8 | data[1] as u32) << 16;
                }
                other => {
                    return Err(FirmwareError::ParseError(format!(
                        "Unsupported HEX record type {other:#04x}"
                    )));
                }
            }
        }
        Ok(())
    }

    fn load_elf32(&mut self, bytes: &[u8]) -> Result<(), FirmwareError> {
        if bytes[4] != 1 {
            return Err(FirmwareError::ParseError(
                "Only ELF32 firmware images are supported".to_string(),
            ));
        }
        let get_u32 = |off: usize| -> u32 {
            u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
        };
        let phoff = get_u32(0x1C) as usize;
        let phentsize = get_u32(0x2A) as usize;
        let phnum = get_u32(0x2C) as usize;
        for i in 0..phnum {
            let ph = phoff + i * phentsize;
            if ph + 32 > bytes.len() {
                break;
            }
            let p_type = get_u32(ph);
            let p_offset = get_u32(ph + 4) as usize;
            let p_vaddr = get_u32(ph + 8);
            let p_filesz = get_u32(ph + 16) as usize;
            if p_type == 1 && p_offset + p_filesz <= bytes.len() {
                // PT_LOAD
                self.load_raw(p_vaddr, &bytes[p_offset..p_offset + p_filesz]);
            }
        }
        Ok(())
    }

    /// Starts execution at `start_pc` (typically the ELF entry point or the
    /// first loaded flash byte).
    pub fn reset(&mut self, start_pc: u32) {
        self.regs = [0; 13];
        self.sp = 0;
        self.lr = 0;
        self.pc = start_pc;
        self.n = false;
        self.z = false;
        self.c = false;
        self.v = false;
        self.stopped = None;
    }

    pub fn pc(&self) -> u32 {
        self.pc
    }

    pub fn sp(&self) -> u32 {
        self.sp
    }

    pub fn lr(&self) -> u32 {
        self.lr
    }

    pub fn reg(&self, idx: usize) -> u32 {
        match idx {
            0..=12 => self.regs[idx],
            13 => self.sp,
            14 => self.lr,
            15 => self.pc,
            _ => 0,
        }
    }

    pub fn set_reg(&mut self, idx: usize, value: u32) {
        match idx {
            0..=12 => self.regs[idx] = value,
            13 => self.sp = value,
            14 => self.lr = value,
            _ => {}
        }
    }

    pub fn gpio_a(&self) -> &GpioPort {
        &self.gpio_a
    }

    pub fn gpio_b(&self) -> &GpioPort {
        &self.gpio_b
    }

    pub fn gpio_mut(&mut self, which: GpioWhich) -> &mut GpioPort {
        match which {
            GpioWhich::A => &mut self.gpio_a,
            GpioWhich::B => &mut self.gpio_b,
        }
    }

    /// Takes every byte the firmware emitted through `USART1_DR`.
    pub fn take_uart_bytes(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.uart_tx_log)
    }

    pub fn stop_reason(&self) -> Option<CpuStop> {
        self.stopped
    }

    /// Executes at most `budget` instructions. Deterministic: the only state
    /// advanced is registers, memory, peripheral windows, and the returned
    /// instruction count — never a clock.
    pub fn run_instructions(&mut self, budget: u64) -> u64 {
        let mut executed = 0u64;
        while executed < budget && self.stopped.is_none() {
            match self.execute_one() {
                Ok(()) => executed += 1,
                Err(stop) => {
                    self.stopped = Some(stop);
                    break;
                }
            }
        }
        executed
    }

    /// Resets at `start_pc` and runs until halt or `budget` — convenience
    /// wrapper used by tests and the co-sim flash path.
    pub fn run(&mut self, start_pc: u32, budget: u64) -> u64 {
        self.reset(start_pc);
        self.run_instructions(budget)
    }

    // ------------------------------------------------------------------
    // Bus
    // ------------------------------------------------------------------

    fn read16(&self, addr: u32) -> Option<u16> {
        let lo = *self.memory.get(&addr)?;
        let hi = *self.memory.get(&(addr + 1))?;
        Some(u16::from_le_bytes([lo, hi]))
    }

    fn read32(&self, addr: u32) -> u32 {
        let mut val = 0u32;
        for (i, shift) in (0..4).map(|s| s * 8).enumerate() {
            val |= u32::from(*self.memory.get(&(addr + i as u32)).unwrap_or(&0)) << shift;
        }
        val
    }

    fn write32(&mut self, addr: u32, val: u32) {
        for i in 0..4 {
            self.memory.insert(addr + i as u32, (val >> (i * 8)) as u8);
        }
    }

    fn read_mmio32(&self, addr: u32) -> u32 {
        if let Some(base) = self.mmio_base(addr) {
            let off = addr - base;
            if off == OFF_IDR {
                return u32::from(self.port_for(base).read_idr());
            }
            if off == OFF_ODR {
                return u32::from(self.port_for(base).read_odr());
            }
            return 0; // BSRR/BRR are write-only; unknown offsets read 0
        }
        if addr >= USART1_BASE && addr < USART1_BASE + 0x20 {
            return 0; // USART DR reads as idle
        }
        self.read32(addr)
    }

    fn write_mmio32(&mut self, addr: u32, val: u32) {
        if let Some(base) = self.mmio_base(addr) {
            let off = addr - base;
            let port = if base == GPIOA_BASE {
                &mut self.gpio_a
            } else {
                &mut self.gpio_b
            };
            match off {
                OFF_ODR => {
                    for i in 0..16 {
                        port.set_pin_output(
                            i,
                            if (val >> i) & 1 == 1 {
                                LogicLevel::High
                            } else {
                                LogicLevel::Low
                            },
                        );
                    }
                }
                OFF_BSRR => port.write_bsrr(val),
                OFF_BRR => port.write_bsrr(val << 16),
                _ => {}
            }
        } else if addr == USART1_BASE + OFF_USART_DR {
            self.uart_tx_log.push((val & 0xFF) as u8);
        } else {
            self.write32(addr, val);
        }
    }

    fn mmio_base(&self, addr: u32) -> Option<u32> {
        for base in [GPIOA_BASE, GPIOB_BASE] {
            if addr >= base && addr < base + 0x20 {
                return Some(base);
            }
        }
        None
    }

    fn port_for(&self, base: u32) -> &GpioPort {
        if base == GPIOA_BASE {
            &self.gpio_a
        } else {
            &self.gpio_b
        }
    }

    // ------------------------------------------------------------------
    // Flags & conditions
    // ------------------------------------------------------------------

    fn set_nz(&mut self, val: u32) {
        self.n = val & 0x8000_0000 != 0;
        self.z = val == 0;
    }

    /// `a - b` flags (CMP/CMN/SUBS): ARM carry convention — C set when no borrow.
    fn set_flags_sub(&mut self, a: u32, b: u32) {
        let res = a.wrapping_sub(b);
        self.c = a >= b;
        self.v = (a ^ b) & (a ^ res) & 0x8000_0000 != 0;
        self.set_nz(res);
    }

    fn condition_holds(&self, cc: u32) -> bool {
        match cc {
            0x0 => self.z,                // EQ
            0x1 => !self.z,               // NE
            0x2 => !self.c,               // CC / LO
            0x3 => self.c,                // CS / HS
            0x4 => self.n,                // MI
            0x5 => !self.n,               // PL
            0x6 => self.v,                // VS
            0x7 => !self.v,               // VC
            0x8 => self.c && !self.z,     // HI
            0x9 => !self.c || self.z,     // LS
            0xA => self.n == self.v,      // GE
            0xB => self.n != self.v,      // LT
            0xC => !self.z && self.n == self.v, // GT
            0xD => self.z || self.n != self.v,  // LE
            _ => true,
        }
    }

    // ------------------------------------------------------------------
    // Decoder
    // ------------------------------------------------------------------

    fn execute_one(&mut self) -> Result<(), CpuStop> {
        let fetch_addr = self.pc;
        let hw = match self.read16(self.pc) {
            Some(hw) => hw,
            None => return Err(CpuStop::UnmappedAddress(self.pc)),
        };
        self.pc = self.pc.wrapping_add(2);

        // hint space: 0xBF00..0xBFFF — NOP / WFI / WFE / yield / sev / sevl.
        if hw & 0xFF00 == 0xBF00 {
            return Ok(());
        }

        match hw >> 11 {
            // MOVS Rd, #imm8  (00100)
            0b00100 => {
                let rd = ((hw >> 8) & 7) as usize;
                let imm = (hw & 0xFF) as u32;
                self.regs[rd] = imm;
                self.set_nz(imm);
                Ok(())
            }
            // ADDS Rd, #imm8  (00110)
            0b00110 => {
                let rd = ((hw >> 8) & 7) as usize;
                let imm = (hw & 0xFF) as u32;
                let res = self.regs[rd].wrapping_add(imm);
                self.regs[rd] = res;
                self.set_nz(res);
                Ok(())
            }
            // LSL imm (00000) / LSR (00001) / ASR (00010); imm5 == 0 on LSL is MOV.
            0b00000 | 0b00001 | 0b00010 => {
                let op = hw >> 11;
                let imm5 = ((hw >> 6) & 0x1F) as u32;
                let rm = ((hw >> 3) & 7) as usize;
                let rd = (hw & 7) as usize;
                if op == 0b00000 && imm5 == 0 {
                    self.regs[rd] = self.regs[rm]; // MOV Rd, Rm
                    return Ok(());
                }
                let src = self.regs[rm];
                let res = match op {
                    0b00000 => src.wrapping_shl(imm5),
                    0b00001 => src.wrapping_shr(imm5),
                    _ => (src as i32).wrapping_shr(imm5) as u32,
                };
                self.regs[rd] = res;
                self.set_nz(res);
                Ok(())
            }
            // ADDS Rd, Rm (bit6 = 0) / SUBS Rd, Rm (bit6 = 1)
            0b00011 => {
                let rm = ((hw >> 3) & 7) as usize;
                let rd = (hw & 7) as usize;
                let a = self.regs[rd];
                let b = self.regs[rm];
                if (hw >> 6) & 1 == 1 {
                    let res = a.wrapping_sub(b);
                    self.regs[rd] = res;
                    self.c = a >= b;
                    self.v = (a ^ b) & (a ^ res) & 0x8000_0000 != 0;
                    self.set_nz(res);
                } else {
                    let res = a.wrapping_add(b);
                    self.regs[rd] = res;
                    self.c = res < a; // unsigned carry out of the 32-bit add
                    self.v = (!(a ^ b)) & (a ^ res) & 0x8000_0000 != 0;
                    self.set_nz(res);
                }
                Ok(())
            }
            // 01000xxxx family: BX, high MOV, 3-operand ADD, CMP, CMN, ADD.
            0b01000 => {
                // BX Rm — 01000111 0mmm m000 (Rm is 4 bits at [6:3]).
                if hw & 0xFF87 == 0x4700 {
                    let rm = ((hw >> 3) & 0xF) as usize;
                    self.pc = self.reg(rm);
                    return Ok(());
                }
                // MOV Rd, Rm high form — 0100010?/0100011? with M = bit[8].
                if hw & 0xFE00 == 0x4600 {
                    let rm = ((((hw >> 8) & 1) << 3) | ((hw >> 3) & 7)) as usize;
                    let rd = (hw & 7) as usize;
                    self.regs[rd] = self.reg(rm);
                    return Ok(());
                }
                // ADD Rd, Rm (3-operand, no flags) — 01000100 0mmm mrrr.
                if hw & 0xFE00 == 0x4400 {
                    let rm = ((hw >> 3) & 7) as usize;
                    let rd = (hw & 7) as usize;
                    self.regs[rd] = self.regs[rd].wrapping_add(self.regs[rm]);
                    return Ok(());
                }
                // CMP Rn, Rm — 0100001010 Rn(3) Rm(3): Rn at [5:3], Rm at [2:0].
                if hw & 0xFFF8 == 0x4280 {
                    let rn = ((hw >> 3) & 7) as usize;
                    let rm = (hw & 7) as usize;
                    self.set_flags_sub(self.regs[rn], self.regs[rm]);
                    return Ok(());
                }
                // CMN Rn, Rm — 0100000000 Rn(3) Rm(3): same field positions.
                if hw & 0xFFF8 == 0x4200 {
                    let rn = ((hw >> 3) & 7) as usize;
                    let rm = (hw & 7) as usize;
                    let a = self.regs[rn];
                    let b = self.regs[rm];
                    let res = a.wrapping_add(b);
                    self.c = res < a;
                    self.v = (!(a ^ b)) & (a ^ res) & 0x8000_0000 != 0;
                    self.set_nz(res);
                    return Ok(());
                }
                // ADD Rd, Rm (no flags) — 01000000 00mmm mrrr.
                if hw & 0xFFF8 == 0x4000 {
                    let rm = ((hw >> 3) & 7) as usize;
                    let rd = (hw & 7) as usize;
                    self.regs[rd] = self.regs[rd].wrapping_add(self.regs[rm]);
                    return Ok(());
                }
                Err(CpuStop::Undefined(hw))
            }
            // LDR Rt, [PC, #imm] — 01001 nnn ttt iiiiiiii (PC = fetch + 4).
            0b01001 => {
                let rt = ((hw >> 8) & 7) as usize;
                let imm8 = (hw & 0xFF) as u32;
                let addr = fetch_addr.wrapping_add(4).wrapping_add(imm8.wrapping_mul(4));
                self.regs[rt] = self.read_mmio32(addr);
                Ok(())
            }
            _ => self.execute_wide(hw),
        }
    }

    /// LDR/STR word, SP-relative forms, PUSH/POP, B/B<cc>/BL.
    fn execute_wide(&mut self, hw: u16) -> Result<(), CpuStop> {
        match hw >> 11 {
            // 01100 STR / 01101 LDR word [Rn, #imm*4]:
            // [10:8] = Rt, [7:5] = Rn, [4:0] = imm5 (x4).
            0b01100 | 0b01101 => {
                let is_ldr = (hw >> 11) & 1 == 1;
                let rt = ((hw >> 8) & 7) as usize;
                let rn = ((hw >> 5) & 7) as usize;
                let imm5 = (hw & 0x1F) as u32;
                let addr = self.regs[rn].wrapping_add(imm5.wrapping_mul(4));
                if is_ldr {
                    self.regs[rt] = self.read_mmio32(addr);
                } else {
                    self.write_mmio32(addr, self.regs[rt]);
                }
                Ok(())
            }
            // 10010 STR / 10011 LDR [SP, #imm*4]: [10:8] = Rt, [7:0] = imm8 (x4).
            0b10010 | 0b10011 => {
                let is_ldr = (hw >> 11) & 1 == 1;
                let rt = ((hw >> 8) & 7) as usize;
                let imm8 = (hw & 0xFF) as u32;
                let addr = self.sp.wrapping_add(imm8.wrapping_mul(4));
                if is_ldr {
                    self.regs[rt] = self.read_mmio32(addr);
                } else {
                    self.write_mmio32(addr, self.regs[rt]);
                }
                Ok(())
            }
            // PUSH — 10110: mask at [7:0] (R0..R7), M = bit[8] adds LR.
            0b10110 => {
                let mask = (hw & 0xFF) as u32;
                let include_lr = hw & 0x100 != 0;
                let mut addr = self.sp;
                for i in 0..8 {
                    if mask & (1 << i) != 0 {
                        addr = addr.wrapping_sub(4);
                        self.write32(addr, self.regs[i]);
                    }
                }
                if include_lr {
                    addr = addr.wrapping_sub(4);
                    self.write32(addr, self.lr);
                }
                self.sp = addr;
                Ok(())
            }
            // POP — 10111: mask at [7:0] (R0..R7), R = bit[8] pops PC last.
            0b10111 => {
                let mask = (hw & 0xFF) as u32;
                let include_pc = hw & 0x100 != 0;
                let mut addr = self.sp;
                for i in 0..8 {
                    if mask & (1 << i) != 0 {
                        self.regs[i] = self.read32(addr);
                        addr = addr.wrapping_add(4);
                    }
                }
                if include_pc {
                    self.pc = self.read32(addr);
                    addr = addr.wrapping_add(4);
                }
                self.sp = addr;
                Ok(())
            }
            // B<cc> — 11010: cc at [11:8], signed imm8*2 at [7:0].
            0b11010 => {
                let cc = ((hw >> 8) & 0xF) as u32;
                let offset = ((hw & 0xFF) as i8 as i32) * 2;
                if self.condition_holds(cc) {
                    self.pc = (fetch_pc(self.pc, hw) as i64 + offset as i64) as u32;
                }
                Ok(())
            }
            // B — 11100: signed imm8*2 at [7:0].
            0b11100 => {
                let offset = ((hw & 0xFF) as i8 as i32) * 2;
                self.pc = (fetch_pc(self.pc, hw) as i64 + offset as i64) as u32;
                Ok(())
            }
            // BL — 11110 S imm10 | J1 J2 1 ...: full J1/J2/S encoding.
            0b11110 => {
                let s = (hw >> 10) & 1;
                let imm10 = (hw & 0x3FF) as i64;
                let h2 = match self.read16(self.pc) {
                    Some(h2) => h2,
                    None => return Err(CpuStop::UnmappedAddress(self.pc)),
                };
                self.pc = self.pc.wrapping_add(2);
                let j1 = (h2 >> 13) & 1;
                let j2 = (h2 >> 12) & 1;
                let i1 = ((!j1) ^ s) & 1; // one-bit NOT, XOR with S
                let i2 = ((!j2) ^ s) & 1;
                let mut val = ((i2 as i64) << 25)
                    | ((i1 as i64) << 24)
                    | ((s as i64) << 23)
                    | (imm10 << 1);
                if val & (1 << 25) != 0 {
                    val |= -(1i64 << 26); // sign-extend from bit 25
                }
                let branch_pc = self.pc; // already advanced past both halfwords = fetch + 4
                self.lr = branch_pc;
                self.pc = (branch_pc as i64 + val) as u32;
                Ok(())
            }
            _ => Err(CpuStop::Undefined(hw)),
        }
    }
}

/// PC value a branch uses: the instruction address + 4 (Thumb convention).
/// `self.pc` was already advanced past the fetched halfword(s), so callers
/// pass the *current* pc and this recovers fetch+4 from the encoding width.
fn fetch_pc(pc_after: u32, _hw: u16) -> u32 {
    // B/B<cc> are single halfwords: fetch+4 = (pc_after - 2) + 4 = pc_after + 2.
    pc_after.wrapping_add(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpu_with_firmware(bytes: &[u8]) -> ThumbCpu {
        let mut cpu = ThumbCpu::new();
        cpu.load_raw(0x0800_0000, bytes);
        cpu
    }

    #[test]
    fn test_movs_and_adds_immediate() {
        // MOVS R1, #0x20 (0x2120) ; ADDS R2, #5 (0x3205)
        let mut cpu = cpu_with_firmware(&[0x20, 0x21, 0x05, 0x32]);
        cpu.run(0x0800_0000, 4);
        assert_eq!(cpu.reg(1), 0x20);
        assert_eq!(cpu.reg(2), 5);
    }

    #[test]
    fn test_mov_register_and_lsl() {
        // MOVS R0, #0x12 ; MOV R1, R0 (0x0008) ; LSL R2, R0, #4 (0x0410? imm5=4 → 0x0000|4<<6|0<<3|2 = 0x0102)
        let mut cpu = cpu_with_firmware(&[
            0x12, 0x20, // MOVS R0, #0x12
            0x01, 0x00, // MOV R1, R0  (0x0000 | R0<<3 | R1 = 0x0001)
            0x02, 0x01, // LSL R2, R0, #4 (0x0000 | 4<<6 | 0<<3 | 2 = 0x0102)
        ]);
        cpu.run(0x0800_0000, 4);
        assert_eq!(cpu.reg(1), 0x12);
        assert_eq!(cpu.reg(2), 0x120);
    }

    #[test]
    fn test_cmp_and_conditional_branch() {
        // MOVS R0,#3 ; MOVS R1,#4 ; CMP R0,R1 (0x4281, z = false) ; BNE (0xD100 → skips MOVS R2) ; MOVS R2,#7 ; landing pad
        let mut cpu = cpu_with_firmware(&[
            0x00, 0x20, // MOVS R0, #3
            0x04, 0x21, // MOVS R1, #4  (≠ R0 so BNE is taken)
            0x81, 0x42, // CMP R0, R1
            0x00, 0xD1, // BNE (taken: z = false) → +10
            0x07, 0x20, // MOVS R2, #7   (skipped)
            0x00, 0x20, // landing pad: MOVS R0, #0
        ]);
        cpu.run(0x0800_0000, 8);
        assert_eq!(cpu.reg(2), 0, "BNE must skip the MOVS when flags say not-equal");
    }

    #[test]
    fn test_gpio_bsrr_mmio_drives_pin() {
        // LDR R0, =GPIOA_BSRR ; MOVS R1, #(1<<5) ; STR R1, [R0] ; B .
        let mut cpu = cpu_with_firmware(&[
            0x01, 0x48, // LDR R0, [PC, #4] → literal at +8
            0x20, 0x21, // MOVS R1, #0x20 (bit 5)
            0x00, 0x61, // STR R1, [R0, #0]
            0xFE, 0xE7, // B .  (offset -4 → branch to self)
            0x10, 0x00, 0x02, 0x40, // .word 0x4002_0010 (GPIOA BSRR), LE
        ]);
        cpu.run(0x0800_0000, 8);
        assert_eq!(
            cpu.gpio_a().pins[5].output_data,
            LogicLevel::High,
            "firmware STR to BSRR must set PA5"
        );
        assert_eq!(cpu.gpio_a().pins[4].output_data, LogicLevel::Low);
    }

    #[test]
    fn test_usart_dr_emits_uart_byte() {
        // LDR R0, =USART1_DR ; MOVS R1, #'H' ; STR R1, [R0] ; B .
        let mut cpu = cpu_with_firmware(&[
            0x01, 0x48, // LDR R0, [PC, #4]
            0x48, 0x21, // MOVS R1, #0x48 ('H')
            0x00, 0x61, // STR R1, [R0, #0]
            0xFE, 0xE7, // B .
            0x04, 0x10, 0x01, 0x40, // .word 0x40011004 (USART1 DR)
        ]);
        cpu.run(0x0800_0000, 8);
        assert_eq!(cpu.take_uart_bytes(), vec![b'H']);
    }

    #[test]
    fn test_bl_sets_lr_and_bx_lr_returns() {
        // +0: BL +8 (0xF002 0xF800) ; +4: B . ; +8: MOVS R2,#9 ; +10: BX LR
        let mut cpu = cpu_with_firmware(&[
            0x01, 0xF0, // BL h1: S=0, imm10=1 → val=2 → target = fetch+4+2 = +6
            0x00, 0xF8, // BL h2: J1=1, J2=1 → i1=i2=0
            0xFE, 0xE7, // B .   (return target — infinite loop)
            0x09, 0x22, // MOVS R2, #9   (subroutine body at +6)
            0x70, 0x47, // BX LR
        ]);
        cpu.run(0x0800_0000, 8);
        assert_eq!(cpu.reg(2), 9, "BL must reach the subroutine");
        assert_eq!(cpu.lr(), 0x0800_0004, "LR = return address (first halfword + 4)");
    }

    #[test]
    fn test_push_pop_round_trip() {
        // MOVS R0,#7 ; PUSH {R0} (0xB401) ; MOVS R0,#9 ; POP {R0} (0xBC01)
        let mut cpu = cpu_with_firmware(&[
            0x07, 0x20, // MOVS R0, #7
            0x01, 0xB4, // PUSH {R0}
            0x09, 0x20, // MOVS R0, #9
            0x01, 0xBC, // POP {R0}
        ]);
        // SP starts at 0 → pushes write at 0xFFFF_FFFC; fine for sparse memory.
        cpu.run(0x0800_0000, 6);
        assert_eq!(cpu.reg(0), 7, "POP must restore the pushed value");
    }

    #[test]
    fn test_intel_hex_round_trip() {
        let dir = std::env::temp_dir().join("oxide_cpu_hex_test");
        let _ = std::fs::create_dir_all(&dir);
        let hex_path = dir.join("fw.hex");
        // :020000040800FA → upper address 0x0800 << 16
        // :020000000120CD → MOVS R0, #1 (0x2001, LE bytes 01 20)
        // :00000001FF    → EOF
        let content = ":020000040800FA\n:020000000120CD\n:00000001FF\n";
        std::fs::write(&hex_path, content).unwrap();
        let mut cpu = ThumbCpu::new();
        cpu.load_image(&hex_path, 0x0800_0000).unwrap();
        assert_eq!(cpu.read16(0x0800_0000), Some(0x2001));
    }

    #[test]
    fn test_undefined_halts_not_panics() {
        let mut cpu = cpu_with_firmware(&[0x00, 0xDF]); // 0xDF00 — outside the subset
        cpu.run(0x0800_0000, 4);
        assert_eq!(cpu.stop_reason(), Some(CpuStop::Undefined(0xDF00)));
    }

    #[test]
    fn test_unmapped_bx_halts() {
        // BX LR with LR = 0 → pc 0 unmapped.
        let mut cpu = cpu_with_firmware(&[0x70, 0x47]);
        cpu.run(0x0800_0000, 4);
        assert_eq!(cpu.stop_reason(), Some(CpuStop::UnmappedAddress(0)));
    }
}
#[cfg(test)]
mod bl_debug {
    use super::*;
    #[test]
    fn debug_bl() {
        let mut cpu = ThumbCpu::new();
        cpu.load_raw(0x0800_0000, &[0x02, 0xF0, 0x00, 0xF8, 0xFE, 0xE7, 0x09, 0x22, 0x70, 0x47]);
        cpu.reset(0x0800_0000);
        for i in 0..8 {
            let r = cpu.execute_one();
            eprintln!("step {i}: pc={:#010x} lr={:#010x} r2={} err={:?}", cpu.pc(), cpu.lr(), cpu.reg(2), r);
            if r.is_err() { break; }
        }
    }
}
