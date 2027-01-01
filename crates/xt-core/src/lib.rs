//! xt-core: the headless xTalk engine.
//!
//! Scripts are parsed, compiled to bytecode, and run by a small virtual
//! machine. The VM keeps its own call stack instead of using Rust's, so a
//! script can pause in the middle of any handler (`wait`) and resume later.
//! The engine knows nothing about terminals or windows: everything the
//! script shows goes through the [`Host`] trait.

mod array_code;
mod ast;
pub mod base64;
mod binfmt;
mod builtins;
pub mod charsets;
mod chunk;
pub mod clipboard;
pub mod color;
mod compile;
pub mod datetime;
mod digest;
pub mod drawing;
pub mod drawing_write;
pub mod effects;
mod error;
pub mod font_file;
pub mod foreign;
mod functions;
pub mod gradients;
pub mod graphic_effects;
mod history;
pub mod inks;
mod interp;
pub mod json;
mod lexer;
pub mod markdown;
pub mod menus;
pub mod music;
mod objects;
mod oxt_search;
pub mod sound_file;
pub use objects::PATTERN_PROPS;
pub mod paint;
mod parser;
pub mod path;
pub mod pictures;
mod printf;
mod printing;
mod regex;
pub mod rtf;
mod segment;
mod shell;
mod topics;
/// Running a shell command, for a host that runs them on the engine's
/// behalf (SHL-1): the native app, for the engine in its web view.
pub use shell::{
    environment_from_wire, environment_to_wire, run_blocking as run_shell_command, set_environment,
    Environment, Output as ShellOutput,
};
pub mod completion;
pub mod script_colors;
pub mod stdlib;
pub mod styles;
mod svg;
pub mod theme;
pub mod tonal;
mod turned;
pub mod two_color;
mod value;
pub mod web;

#[cfg(test)]
mod tests;

pub use ast::*;
pub use error::XtError;
pub use interp::{
    format_number, is_oxt_name, long_version, take_amount, url_decode, url_encode, url_parts,
    CountUnit, DebugPlace, DebugScope, DebugStep, DebugVariable, DialogRequest, EditEvent,
    FileInfo, Host, HostEvent, HostReply, Interpreter, LaunchKind, Modifiers, NativeFn, OpenMode,
    Pending, PickRequest, PreviewFrame, ProcessCall, ProcessRequest, ReadAmount, SecureOptions,
    SocketCall, SocketKind, SocketRequest, Sound, Status, StreamReply, SystemFact, Warning,
};
pub use objects::{PartNode, ICONS, PLACED};
pub use paint::{ImageCodec, Pixels};

/// The names the engine knows, for documentation checks (DIC-2).
pub mod names {
    /// The native built-in functions, lowercase.
    pub fn builtin_functions() -> &'static [&'static str] {
        crate::builtins::names()
    }
    /// Functions the engine handles itself, outside the built-in table,
    /// because they need the host or the running handler (`shell`,
    /// `files(path)`), lowercase. Not in `builtin_functions`, so the parser
    /// treats their words as it does any other name (a variable `files`).
    pub fn engine_functions() -> &'static [&'static str] {
        &[
            "shell",
            "flushEvents",
            "hostinfo",
            "value",
            "files",
            "folders",
            "urlencode",
            "urldecode",
            "brushsvg",
            "matchtext",
            "matchchunk",
            "replacetext",
            "merge",
            "matrixmultiply",
            "transpose",
            "arrayencode",
            "arraydecode",
            "extents",
            "vectordotproduct",
            "md5digest",
            "sha1digest",
            "messagedigest",
            "uuid",
            "randombytes",
            "urlstatus",
            "cachedurls",
            "urlerrordata",
            "urllasthttpheaders",
            "urllastrhheaders",
        ]
    }
    /// The commands the engine understands (LST-1).
    pub fn commands() -> &'static [&'static str] {
        crate::parser::COMMAND_NAMES
    }
    /// The built-in constants, lowercase (LST-1).
    pub fn constants() -> &'static [&'static str] {
        crate::interp::CONSTANT_NAMES
    }
    /// The words the dictionary has as a `command`, `function`, or
    /// `property` that works, as it writes them (LST-1): some are read by
    /// the parser or the page, and are in no other list. A test keeps the
    /// file in step (DIC-6).
    pub fn documented(kind: &str) -> impl Iterator<Item = &'static str> {
        include_str!("known-words.txt")
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find(|(k, _)| *k == kind)
            .map_or("", |(_, words)| words)
            .split_whitespace()
    }
    /// The built-in object properties, lowercase.
    pub fn properties() -> Vec<String> {
        crate::objects::property_names()
    }
}
pub use parser::{music_forms, parse_script, parse_script_hc, MusicForm, Span};
pub use value::{Array, Bytes, Kind as ValueKind, Value};
