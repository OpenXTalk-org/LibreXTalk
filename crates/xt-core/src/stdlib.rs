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
use crate::objects::{kind_of_word, KindRegistry};
use crate::parser::parse_script;

/// The standard kinds' definitions, which also give the kind words
/// (PRT-12).
pub const PARTS: &str = include_str!("stdlib/parts.xt");

/// The data grid (DGR-1): a part too, but no kind word of the language.
const DATA_GRID: &str = include_str!("stdlib/datagrid.xt");

/// The library's modules: a name and its xTalk source.
pub const MODULES: &[(&str, &str)] = &[
    ("system", include_str!("stdlib/system.xt")),
    ("menus", include_str!("stdlib/menus.xt")),
    ("keys", include_str!("stdlib/keys.xt")),
    ("move", include_str!("stdlib/move.xt")),
    ("cards", include_str!("stdlib/cards.xt")),
    ("geometry", include_str!("stdlib/geometry.xt")),
    ("drawing", include_str!("stdlib/drawing.xt")),
    ("edit", include_str!("stdlib/edit.xt")),
    ("ide", include_str!("stdlib/ide.xt")),
    ("msgbox", include_str!("stdlib/msgbox.xt")),
    ("icons", include_str!("stdlib/icons.xt")),
    ("images", include_str!("stdlib/images.xt")),
    ("media", include_str!("stdlib/media.xt")),
    ("recording", include_str!("stdlib/recording.xt")),
    ("midi", include_str!("stdlib/midi.xt")),
    ("outlines", include_str!("stdlib/outlines.xt")),
    ("packages", include_str!("stdlib/packages.xt")),
    ("externals", include_str!("stdlib/externals.xt")),
    ("xml", include_str!("stdlib/xml.xt")),
    ("parts", PARTS),
    ("datagrid", DATA_GRID),
];

/// The modules that hold part definitions. `kinds()` reads only these:
/// the parser asks for the kinds' property names while it reads any
/// module (EXP-7), so reading every module here would wait on itself.
const PART_MODULES: &[(&str, &str)] = &[("parts", PARTS), ("datagrid", DATA_GRID)];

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
            handler.keyed = def.keyed;
            // Found only by the library's own calls (HND-19).
            handler.private = def.private;
            // One handler a name: a second would silently take the
            // first's place (a message box `resizeStack` once hid the
            // geometry library's), so it stops the engine, as a syntax
            // error in the library does, and every test catches it.
            if table.insert(def.key(), Rc::new(handler)).is_some() {
                panic!(
                    "standard library module {module}: {} is already a handler of another module",
                    def.name
                );
            }
        }
    }
    table
}

/// The standard kinds, from the library's `part ... end part` definitions
/// of built-in kinds (PRT-10): `part button` gives the button kind its
/// properties. Only the library may define a built-in kind; a script that
/// tries gets a "built-in kind" error.
pub fn kinds() -> KindRegistry {
    let mut registry = KindRegistry::default();
    for (module, source) in PART_MODULES {
        let script = match parse_script(source) {
            Ok(script) => script,
            Err(err) => panic!("standard library module {module}: {}", err.message),
        };
        for def in &script.parts {
            // Kinds that aren't built in (player, browser) are scripted
            // kinds; `scripted_parts` gives those.
            let Some((kind, false)) = kind_of_word(&def.name) else {
                continue;
            };
            assert!(
                def.handlers.is_empty() && def.contains.is_empty() && def.extends == "part",
                "standard library module {module}: the {} kind has only properties for now",
                def.name
            );
            for decl in &def.props {
                if let Err(e) = crate::objects::check_type(decl, &decl.default.as_str().into()) {
                    panic!(
                        "standard library module {module}: {}: {}",
                        def.name, e.message
                    );
                }
            }
            registry.define(kind, def.props.clone());
            registry.define_messages(kind, def.messages.clone());
        }
    }
    registry.inherit_from_part();
    registry
}

/// The library's scripted kinds (PRT-11): definitions whose names aren't
/// built-in kinds, such as `player` and `browser`. The engine registers
/// them like a script's, so a script may still define its own.
pub fn scripted_parts() -> Vec<crate::ast::PartDefAst> {
    let mut defs = Vec::new();
    for (module, source) in PART_MODULES {
        let script = parse_script(source)
            .unwrap_or_else(|err| panic!("standard library module {module}: {}", err.message));
        defs.extend(
            script
                .parts
                .into_iter()
                .filter(|d| kind_of_word(&d.name).is_none()),
        );
    }
    defs
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_module_compiles_and_has_no_loose_statements() {
        for (module, source) in super::MODULES {
            let script = crate::parser::parse_script(source)
                .unwrap_or_else(|e| panic!("{module}: {}", e.message));
            assert!(script.main.is_empty(), "{module} has loose statements");
            assert!(
                !script.handlers.is_empty() || !script.parts.is_empty(),
                "{module} has no handlers and no parts"
            );
        }
    }
}
