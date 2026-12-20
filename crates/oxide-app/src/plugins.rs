//! WASM plugin host (H2H-PLAN H1): wasmtime-sandboxed plugins.
//!
//! The **MCP tool surface IS the plugin ABI** for agent callers
//! (`oxide-cli mcp` lists it; it grows per phase — H3 ratchet). The
//! wasmtime sandbox is the OS-style isolation for user-supplied
//! plugins (niche injection: OS-style sandboxing).
//!
//! Hard invariant: **no raw pointers cross the WASM boundary** —
//! plugin calls carry copied values (i32/f64) through linear memory,
//! never host references. The sandbox enforces it: the plugin sees
//! only its own memory space.

/// A compiled, sandboxed WASM plugin.
#[derive(Debug)]
pub struct WasmPlugin {
    name: String,
    engine: wasmtime::Engine,
    module: wasmtime::Module,
}

/// Plugin failures — compile, instantiate, or call. Honest errors,
/// never panics across the boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginError {
    Compile(String),
    Instantiate(String),
    Call(String),
}

impl std::fmt::Display for PluginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Compile(e) => write!(f, "plugin compile: {e}"),
            Self::Instantiate(e) => write!(f, "plugin instantiate: {e}"),
            Self::Call(e) => write!(f, "plugin call: {e}"),
        }
    }
}

impl std::error::Error for PluginError {}

impl WasmPlugin {
    /// Compile a plugin's WASM bytes. A malformed module is a
    /// `Compile` error, never a panic — untrusted input, like every
    /// other boundary in the app.
    pub fn new(name: impl Into<String>, wasm: &[u8]) -> Result<Self, PluginError> {
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, wasm)
            .map_err(|e| PluginError::Compile(e.to_string()))?;
        Ok(Self {
            name: name.into(),
            engine,
            module,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Invoke the plugin's exported `add(i32, i32) -> i32` entry —
    /// the minimal sandboxed ABI. Values are copied into the sandbox;
    /// no host reference crosses the boundary.
    pub fn call_add(&self, a: i32, b: i32) -> Result<i32, PluginError> {
        let mut store = wasmtime::Store::new(&self.engine, ());
        let linker = wasmtime::Linker::new(&self.engine);
        let instance = linker
            .instantiate(&mut store, &self.module)
            .map_err(|e| PluginError::Instantiate(e.to_string()))?;
        let add = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "add")
            .map_err(|e| PluginError::Instantiate(e.to_string()))?;
        add.call(&mut store, (a, b))
            .map_err(|e| PluginError::Call(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hand-written WAT plugin — the wasmtime sandbox executes it
    /// exactly as a user-supplied `.wasm` would.
    const ADD_PLUGIN: &str = r#"
        (module
            (func (export "add") (param i32 i32) (result i32)
                local.get 0
                local.get 1
                i32.add))
    "#;

    #[test]
    fn sandboxed_plugin_adds_across_the_boundary() {
        let wasm = wat::parse_str(ADD_PLUGIN).expect("wat compiles");
        let plugin = WasmPlugin::new("add", &wasm).expect("module compiles");
        assert_eq!(plugin.name(), "add");
        assert_eq!(plugin.call_add(2, 3).expect("call"), 5);
        assert_eq!(plugin.call_add(-7, 7).expect("call"), 0);
        // Re-entrancy: the same compiled module serves repeated calls.
        assert_eq!(plugin.call_add(40, 2).expect("call"), 42);
    }

    #[test]
    fn malformed_wasm_fails_compile_honestly() {
        let err = WasmPlugin::new("bad", b"\x00\x01\x02").expect_err("garbage must fail");
        assert!(matches!(err, PluginError::Compile(_)), "{err}");
    }

    #[test]
    fn missing_export_fails_instantiate_honestly() {
        // A module without the `add` export instantiates but the
        // typed-func lookup fails — an honest Call/Instantiate error.
        let wat = r#"(module (func (export "other") (result i32) i32.const 1))"#;
        let wasm = wat::parse_str(wat).unwrap();
        let plugin = WasmPlugin::new("no-add", &wasm).unwrap();
        assert!(plugin.call_add(1, 2).is_err());
    }
}
