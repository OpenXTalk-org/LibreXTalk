//! The xTalk Standard Library layer (CLAUDE.md 5.3, R9).
//!
//! Handlers written in xTalk, built into the engine. They sit in the
//! message path after every object and after the handlers a script loads
//! (`on` and `function` at the top level), and before the native built-in
//! functions:
//!
//! ```text
//! object -> groups -> card -> background -> stack
//!    -> loaded handlers -> standard library -> built-ins
//! ```
//!
//! So a script's own handler of the same name always wins (the library is
//! *overridable*), but no script can change or remove a library handler (it
//! is *immutable*: it lives in its own table, which `load` and `set the
//! script` never touch). Library handlers are *trusted*: they alone may
//! call `hostInfo(key)` (LIB-4).
//!
//! The sources are compiled into the engine with `include_str!`, so the
//! library needs no files at run time. `Interpreter::bare()` leaves it out
//! (reducibility, 5.2).

use std::collections::HashMap;
use std::rc::Rc;

use crate::compile::{compile_handler, Handler};
use crate::parser::parse_script;

/// The library's modules: a name and its xTalk source.
pub const MODULES: &[(&str, &str)] = &[
    ("system", include_str!("stdlib/system.xt")),
    ("menus", include_str!("stdlib/menus.xt")),
    ("keys", include_str!("stdlib/keys.xt")),
];

/// Compile every module into one table of trusted handlers, by lowercase
/// name. A later module's handler replaces an earlier one's.
///
/// The sources are part of the engine and a test compiles them, so a
/// syntax error here is a bug in the engine, reported by name.
pub fn load() -> HashMap<String, Rc<Handler>> {
    let mut table = HashMap::new();
    for (module, source) in MODULES {
        let script = match parse_script(source) {
            Ok(script) => script,
            Err(err) => panic!("standard library module {module}: {}", err.message),
        };
        for def in &script.handlers {
            let mut handler = compile_handler(&def.name, &def.params, &def.body);
            handler.trusted = true;
            table.insert(def.key(), Rc::new(handler));
        }
    }
    table
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_module_compiles_and_has_no_loose_statements() {
        for (module, source) in super::MODULES {
            let script = crate::parser::parse_script(source)
                .unwrap_or_else(|e| panic!("{module}: {}", e.message));
            assert!(script.main.is_empty(), "{module} has loose statements");
            assert!(!script.handlers.is_empty(), "{module} has no handlers");
        }
    }
}
