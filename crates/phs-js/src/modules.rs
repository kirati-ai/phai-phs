//! Module loader and cache for converted ES modules and CommonJS `require` (PHS-ท2).
//!
//! Each converted module registers its initializer `fn(&mut Agent, ObjRef) -> JsResult<Value>`
//! where the `ObjRef` is the module's exports object (also accessible as `module.exports` for
//! CommonJS). Requiring or importing the same specifier twice returns the cached exports object.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::{env_def, env_new, Agent, HostFn, JsResult, ObjRef, Value};

/// Function that initializes a module's exports object when first loaded.
pub type ModuleInit = Rc<dyn Fn(&mut Agent, ObjRef) -> JsResult<Value>>;

#[derive(Default)]
struct RegistryInner {
    factories: HashMap<String, ModuleInit>,
    cache: HashMap<String, ObjRef>,
}

/// Shared module registry for one `Js` runtime.
#[derive(Clone, Default)]
pub struct ModuleRegistry {
    inner: Rc<RefCell<RegistryInner>>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a module factory under `specifier` (e.g. `"node:path"`, `"express"`, `"./util"`).
    pub fn register(&self, specifier: &str, init: ModuleInit) {
        let mut inner = self.inner.borrow_mut();
        inner.factories.insert(specifier.to_string(), init);
    }

    /// Registers a pre-built exports object under `specifier`.
    pub fn register_object(&self, specifier: &str, exports: ObjRef) {
        let mut inner = self.inner.borrow_mut();
        inner.cache.insert(specifier.to_string(), exports);
    }

    /// Normalizes specifiers like `"node:path"` -> `"path"` if the bare name is registered.
    fn lookup_key(&self, specifier: &str) -> String {
        let inner = self.inner.borrow();
        if inner.cache.contains_key(specifier) || inner.factories.contains_key(specifier) {
            return specifier.to_string();
        }
        if let Some(stripped) = specifier.strip_prefix("node:") {
            if inner.cache.contains_key(stripped) || inner.factories.contains_key(stripped) {
                return stripped.to_string();
            }
        } else {
            let with_node = format!("node:{specifier}");
            if inner.cache.contains_key(&with_node) || inner.factories.contains_key(&with_node) {
                return with_node;
            }
        }
        // Strip trailing `.js` / `.ts` / `.mjs` / `.cjs` for relative paths.
        if specifier.starts_with('.') {
            for ext in [".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs"] {
                if let Some(base) = specifier.strip_suffix(ext) {
                    if inner.cache.contains_key(base) || inner.factories.contains_key(base) {
                        return base.to_string();
                    }
                }
            }
        }
        specifier.to_string()
    }

    /// Loads (or returns from cache) the module identified by `specifier`.
    pub fn load(&self, a: &mut Agent, specifier: &str) -> JsResult<ObjRef> {
        let key = self.lookup_key(specifier);
        if let Some(&cached) = self.inner.borrow().cache.get(&key) {
            return Ok(cached);
        }
        let factory = self.inner.borrow().factories.get(&key).cloned();
        let Some(init) = factory else {
            return Err(a.type_error(&format!("Cannot find module '{specifier}'")));
        };
        let exports = env_new(a, Value::Undefined);
        // Cache before calling init so circular imports see the live exports object.
        self.inner.borrow_mut().cache.insert(key.clone(), exports);
        match init(a, exports) {
            Ok(_) => Ok(exports),
            Err(e) => {
                self.inner.borrow_mut().cache.remove(&key);
                Err(e)
            }
        }
    }

    /// Installs global `require(specifier)` on `globalThis`.
    pub fn install_require(&self, a: &mut Agent) {
        let reg = self.clone();
        let req_fn: HostFn = Rc::new(move |a, c| {
            let spec = crate::to_str(a, c.arg(0))?;
            let exports = reg.load(a, &spec)?;
            Ok(Value::Object(exports))
        });
        let f = a.new_host_function("require", 1, false, req_fn);
        let g = a.vm.realm.global_object;
        let k = a.key("require");
        let _ = a.create_data_property_or_throw(g, k, Value::Object(f));
    }

    /// Installs CommonJS `module` (`{ exports }`) and `exports` bindings onto a module env.
    pub fn bind_cjs(&self, a: &mut Agent, env: ObjRef, exports: ObjRef) -> JsResult<()> {
        let module = a.new_plain_object();
        let ek = a.key("exports");
        a.create_data_property_or_throw(module, ek, Value::Object(exports))?;
        env_def(a, env, "exports", Value::Object(exports))?;
        env_def(a, env, "module", Value::Object(module))?;
        Ok(())
    }
}
