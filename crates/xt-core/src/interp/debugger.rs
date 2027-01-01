//! The debugger's half in the engine (DBG-2 to DBG-9, DBG-12): pausing a
//! script at a line, stepping, and reading what its variables hold. The
//! design and its reasons are in `docs/design/debugger.md`.
//!
//! A paused script stays where it is on the stack of running handlers, as
//! the script that opened a modal stack does (WIN-11). The debugger's own
//! handlers run on top of it; when they are done, the engine is back at the
//! paused script and says so again, until [`Interpreter::debug_go`].
//!
//! This is a child module of `interp`, so it can use the interpreter's
//! private fields: Rust lets a module see what its parents keep private.

use super::*;
use std::collections::BTreeSet;

/// What the person chose to do with a paused script (DBG-7, DBG-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugStep {
    /// Go on to the next breakpoint.
    Continue,
    /// Stop at the next line to run, in whatever handler.
    Into,
    /// Stop at the next line of this handler, or of the one that called it.
    Over,
    /// Stop when back in the handler that called this one.
    Out,
    /// End every running handler.
    Stop,
}

/// A running handler, as `the executionContexts` has it (DBG-12).
#[derive(Debug, Clone, PartialEq)]
pub struct DebugPlace {
    /// Which handler, for [`Interpreter::debug_variables`].
    pub level: usize,
    /// The long id of the object whose handler it is; empty for statements
    /// outside any object's script.
    pub object: String,
    pub handler: String,
    /// The line of the script, from 1.
    pub line: usize,
    /// The long id of the behavior whose script it is in, if it is.
    pub behavior: Option<String>,
}

/// Where a variable of a paused handler lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugScope {
    Parameter,
    /// Also `it`.
    Local,
    /// Declared with `local` outside the script's handlers (VAR-2).
    Script,
    Global,
    /// `the result`, which can't be set.
    Result,
}

/// A variable of a paused handler.
#[derive(Debug, Clone)]
pub struct DebugVariable {
    pub name: String,
    pub scope: DebugScope,
    pub value: Value,
}

/// When to pause next, besides at breakpoints. The numbers are how many
/// handlers were running when the step began, so that a handler that calls
/// itself isn't taken for the one being stepped (DBG-8).
#[derive(Clone, Copy, PartialEq)]
enum Until {
    Breakpoint,
    NextLine,
    LineAt(usize),
    LineBelow(usize),
}

/// The state while debugging is on (DBG-2).
pub(super) struct Debugger {
    /// The lines with a breakpoint, by object.
    breakpoints: HashMap<ObjId, BTreeSet<usize>>,
    /// The debugger's own stacks, by lowercase name: never paused, and the
    /// only ones that get events while a script is paused (DBG-4, DBG-6).
    stacks: Vec<String>,
    until: Until,
    paused: Option<Pause>,
    /// Chosen by `debug_go`, done once the debugger's handlers have ended.
    go: Option<DebugStep>,
    /// The paused instruction runs now: don't pause at it again.
    skip: bool,
    /// DBG-13: the paused handler `debugDo` runs in, if not the newest.
    context: Option<usize>,
    /// `the traceStack` and `the traceAbort` (DBG-14).
    trace_stack: String,
    abort: bool,
    /// A `traceBreak` was sent, so a `traceDone` is still to come.
    told: bool,
    /// The pause has just begun: the `traceBreak` is to be sent.
    news: bool,
}

/// A paused script, and what the debugger's handlers might change that
/// isn't their own (DBG-5). What belongs to each handler, such as its
/// delimiters and `it`, needs no keeping.
struct Pause {
    /// How many handlers were running.
    depth: usize,
    result: Value,
    default_stack: Option<ObjId>,
    /// The open stacks, the front one first: `the topStack` is the script's
    /// again when it goes on, not the Script Editor.
    open: Vec<ObjId>,
    lock_screen: bool,
    lock_messages: bool,
    hints: Vec<(&'static str, Option<String>)>,
    held_menus: HashMap<Option<ObjId>, Value>,
    error_locker: Option<ObjId>,
    selection: Option<(ObjId, usize, usize)>,
    focused: Option<ObjId>,
    last_event: Option<(String, bool)>,
    passed_out: Option<String>,
    mouse_clicked: bool,
    rng: u64,
}

const KEPT_HINTS: [&str; 6] = [
    "lockmoves",
    "lockrecent",
    "lockmenus",
    "lockerrordialogs",
    "lockcursor",
    "cursor",
];

/// A line of `the executionContexts`.
fn context_line(place: &DebugPlace) -> String {
    let behavior = place.behavior.as_ref().map(|b| format!(",{b}"));
    let behavior = behavior.unwrap_or_default();
    format!(
        "{},{},{}{behavior}",
        place.object, place.handler, place.line
    )
}

impl Interpreter {
    /// DBG-2: turn debugging on or off. It is off at first, and then
    /// `breakpoint` does nothing. Turning it off lets a paused script go on.
    pub fn set_debugging(&mut self, on: bool) {
        if !on {
            self.debug_resume();
            self.debug = None;
        } else if self.debug.is_none() {
            self.debug = Some(Box::new(Debugger {
                breakpoints: HashMap::new(),
                stacks: Vec::new(),
                until: Until::Breakpoint,
                paused: None,
                go: None,
                skip: false,
                context: None,
                trace_stack: String::new(),
                abort: false,
                told: false,
                news: false,
            }));
        }
    }

    /// The names of the debugger's own stacks (DBG-4, DBG-6). A name also
    /// stands for its numbered ones, as `Script Editor 2` (IDE-10). The
    /// first that there is gets the trace messages (DBG-15).
    pub fn set_debugger_stacks(&mut self, names: &[&str]) {
        if let Some(debug) = &mut self.debug {
            debug.stacks = names.iter().map(|n| n.to_lowercase()).collect();
        }
    }

    /// DBG-10: the lines of an object's script with a breakpoint, in place
    /// of those it had. Nothing happens while debugging is off.
    pub fn set_breakpoints(&mut self, reference: &str, lines: &[usize]) -> Result<(), XtError> {
        let object = self.world.lookup_ref(reference)?;
        if let Some(debug) = &mut self.debug {
            if lines.is_empty() {
                debug.breakpoints.remove(&object);
            } else {
                let lines = lines.iter().copied().collect();
                debug.breakpoints.insert(object, lines);
            }
        }
        Ok(())
    }

    /// Is a script paused, with none of the debugger's handlers running?
    pub fn is_paused(&self) -> bool {
        self.debug_floor() > 0 && self.debug_floor() == self.frames.len()
    }

    /// DBG-7: let the paused script go on. Called by one of the debugger's
    /// own handlers, it does so once that handler has ended.
    pub fn debug_go(&mut self, step: DebugStep) -> Result<(), XtError> {
        match &mut self.debug {
            Some(debug) if debug.paused.is_some() => {
                debug.go = Some(step);
                Ok(())
            }
            _ => Err(XtError::new("No script is paused")),
        }
    }

    /// Pause at the next line any script runs, as a step would: to follow
    /// what an event does from its beginning. Call it once the event has been
    /// sent, before `run`.
    pub fn step_from_the_start(&mut self) {
        if let Some(debug) = &mut self.debug {
            debug.until = Until::NextLine;
        }
    }

    /// The handlers of the paused script, or of the one running: the newest
    /// last. The library's own are left out, and so is code run by `do`,
    /// which has lines no editor shows.
    pub fn debug_places(&self) -> Vec<DebugPlace> {
        let paused = self.debug_floor();
        let count = if paused > 0 {
            paused
        } else {
            self.frames.len()
        };
        let places = self.frames[..count].iter().enumerate();
        places
            .filter(|(_, f)| !f.handler.trusted && !f.borrows)
            .map(|(level, f)| {
                let name = |id| self.world.name_form(id, "long id").unwrap_or_default();
                // The instruction that runs has been counted already; the
                // one a script is paused at hasn't.
                let waiting = paused > 0 && level + 1 == paused;
                let at = f.pc.saturating_sub(usize::from(!waiting));
                DebugPlace {
                    level,
                    object: f.me.map(name).unwrap_or_default(),
                    handler: f.handler.name.clone(),
                    line: f.handler.lines.get(at).map_or(0, |l| l + 1),
                    behavior: f.script_of.map(name),
                }
            })
            .collect()
    }

    /// DBG-12: `the executionContexts`, as OpenXTalk documents it.
    pub(super) fn execution_contexts(&self) -> String {
        let places = self.debug_places().into_iter();
        let lines = places
            .filter(|p| !p.object.is_empty())
            .map(|p| context_line(&p));
        lines.collect::<Vec<_>>().join("\n")
    }

    /// The variables of a running handler: its parameters in order, then
    /// its locals, its script's, and the globals it declares, by name.
    pub fn debug_variables(&self, level: usize) -> Vec<DebugVariable> {
        let Some(frame) = self.frames.get(self.holder_of(level)) else {
            return Vec::new();
        };
        let variable = |name: &str, scope, value: &Value| DebugVariable {
            name: name.to_string(),
            scope,
            value: value.clone(),
        };
        let mut list = Vec::new();
        let mut seen = HashSet::new();
        for param in &self.frames[level].handler.params {
            let name = param.trim_start_matches('@');
            if let Some(value) = frame.locals.get(&name.to_lowercase()) {
                seen.insert(name.to_lowercase());
                list.push(variable(name, DebugScope::Parameter, value));
            }
        }
        let mut add = |mut found: Vec<(&String, &Value)>, scope| {
            // Loop counters start with `#`, and `$` is the environment.
            found.retain(|(name, _)| !name.starts_with(['#', '$']) && !seen.contains(*name));
            found.sort_by_key(|(name, _)| *name);
            seen.extend(found.iter().map(|(name, _)| name.to_string()));
            list.extend(found.iter().map(|(name, v)| variable(name, scope, v)));
        };
        add(frame.locals.iter().collect(), DebugScope::Local);
        add(self.script_values(level), DebugScope::Script);
        let globals = frame.globals.iter();
        add(
            globals
                .filter_map(|n| self.globals.get_key_value(n))
                .collect(),
            DebugScope::Global,
        );
        let paused = self.debug.as_ref().and_then(|d| d.paused.as_ref());
        let result = paused.map_or(&self.result, |p| &p.result);
        list.push(variable("the result", DebugScope::Result, result));
        list
    }

    /// Give a variable of a running handler another value.
    pub fn set_debug_variable(
        &mut self,
        level: usize,
        name: &str,
        value: impl Into<Value>,
    ) -> Result<(), XtError> {
        let key = name.to_lowercase();
        let found = self.debug_variables(level);
        let scope = found.iter().find(|v| v.name.eq_ignore_ascii_case(name));
        let holder = self.holder_of(level);
        let slot = match scope.map(|v| v.scope) {
            Some(DebugScope::Parameter | DebugScope::Local) => {
                self.frames[holder].locals.get_mut(&key)
            }
            Some(DebugScope::Global) => self.globals.get_mut(&key),
            Some(DebugScope::Script) => match self.script_place(level) {
                Some(place) => self.script_local_mut(place, key),
                None => None,
            },
            Some(DebugScope::Result) | None => None,
        };
        match slot {
            Some(slot) => {
                *slot = value.into();
                Ok(())
            }
            None => Err(XtError::new(format!("There is no variable {name} to set"))),
        }
    }

    /// Where the locals of a handler's whole script are (VAR-2, BHV-4).
    fn script_place(&self, level: usize) -> Option<ScriptLocal> {
        let frame = self.frames.get(level)?;
        match (frame.me, &frame.part, frame.script_of) {
            (Some(me), Some(part), _) => Some(ScriptLocal::Part(me, Rc::clone(part))),
            (Some(me), None, Some(b)) => Some(ScriptLocal::Behavior(me, b)),
            (Some(me), None, None) => Some(ScriptLocal::Object(me)),
            (None, ..) => None,
        }
    }

    fn script_values(&self, level: usize) -> Vec<(&String, &Value)> {
        let Some(place) = self.script_place(level) else {
            return Vec::new();
        };
        let names = match &place {
            ScriptLocal::Object(id) | ScriptLocal::Behavior(_, id) => {
                self.world.get(*id).map(|o| &o.script_locals)
            }
            ScriptLocal::Part(_, part) => self.world.parts.get(&**part).map(|d| &d.locals),
            ScriptLocal::Loose => None,
        };
        let names = names.into_iter().flat_map(|locals| locals.keys());
        names
            .filter_map(|n| Some((n, self.script_local_value(&place, n)?)))
            .collect()
    }

    /// DBG-13: run statements with the variables, `me`, and delimiters of a
    /// paused handler, the one `the debugContext` names. With no script
    /// paused it is `do`.
    pub(super) fn debug_do(&mut self, handler: Handler) -> Result<(), XtError> {
        let Some(newest) = self.debug_floor().checked_sub(1) else {
            return self.push_borrowing_frame(handler, false);
        };
        let debug = self.debug.as_ref();
        let level = debug.and_then(|d| d.context).unwrap_or(newest);
        let holder = self.holder_of(level);
        self.push_frame_borrowing_from(holder, handler, false)?;
        // `the result` is the paused script's while it runs.
        let paused = self.debug.as_ref().and_then(|d| d.paused.as_ref());
        if let Some(result) = paused.map(|p| p.result.clone()) {
            let before = std::mem::replace(&mut self.result, result);
            self.frame_mut().result_before = Some(before);
        }
        Ok(())
    }

    /// The debugger's properties (DBG-11, DBG-13, DBG-14): empty or false
    /// while debugging is off.
    pub(super) fn debug_property(&self, name: &str) -> String {
        let Some(debug) = &self.debug else {
            let truth = matches!(name, "tracereturn" | "traceabort");
            return if truth { "false".into() } else { String::new() };
        };
        match name {
            "breakpoints" => {
                let mut list = Vec::new();
                for (id, lines) in &debug.breakpoints {
                    if let Some(object) = self.world.name_form(*id, "long id") {
                        list.extend(lines.iter().map(|l| (object.clone(), *l)));
                    }
                }
                list.sort();
                let lines = list.iter().map(|(object, line)| format!("{object},{line}"));
                lines.collect::<Vec<_>>().join("\n")
            }
            "debugcontext" => {
                let places = self.debug_places();
                let place = places.iter().find(|p| Some(p.level) == debug.context);
                place.map(context_line).unwrap_or_default()
            }
            "tracestack" => debug.trace_stack.clone(),
            "traceabort" => debug.abort.to_string(),
            _ => debug.go.is_some().to_string(),
        }
    }

    /// Set one of them; without effect while debugging is off.
    pub(super) fn set_debug_property(&mut self, name: &str, value: &str) -> Result<(), XtError> {
        if self.debug.is_none() {
            return Ok(());
        }
        let value = value.trim();
        let truth = value.eq_ignore_ascii_case("true");
        match name {
            "breakpoints" => {
                // `<object>,<line>` a line. An object that is gone is left
                // out: its breakpoints went with it.
                let mut all: HashMap<ObjId, BTreeSet<usize>> = HashMap::new();
                for given in value.lines() {
                    let Some((object, line)) = given.rsplit_once(',') else {
                        continue;
                    };
                    if let (Ok(id), Ok(line)) = (self.world.lookup_ref(object), line.trim().parse())
                    {
                        all.entry(id).or_default().insert(line);
                    }
                }
                if let Some(debug) = &mut self.debug {
                    debug.breakpoints = all;
                }
            }
            "debugcontext" => {
                // A line of `the executionContexts`, or its number.
                let places = self.debug_places();
                let mut shown = places.iter().filter(|p| !p.object.is_empty());
                let place = match value.parse::<usize>() {
                    Ok(number) => number.checked_sub(1).and_then(|n| shown.nth(n)),
                    Err(_) => shown.rfind(|p| context_line(p) == value),
                };
                let level = place.map(|p| p.level);
                if level.is_none() && !value.is_empty() && value != "0" {
                    return Err(XtError::new(format!(
                        "\"{value}\" isn't a line of the executionContexts"
                    )));
                }
                if let Some(debug) = &mut self.debug {
                    debug.context = level;
                }
            }
            "tracestack" => {
                if let Some(debug) = &mut self.debug {
                    debug.trace_stack = value.to_string();
                }
            }
            "traceabort" => {
                if let Some(debug) = &mut self.debug {
                    debug.abort = truth;
                }
            }
            _ => return self.trace_return(value),
        }
        Ok(())
    }

    /// DBG-14: `set the traceReturn to true` lets the paused script go on:
    /// to its end with `the traceAbort`, else to the next line while `the
    /// traceStack` names a stack, else to the next breakpoint. Our own
    /// "into", "over", and "out" say which step.
    fn trace_return(&mut self, how: &str) -> Result<(), XtError> {
        let Some(debug) = self.debug.as_mut().filter(|d| d.paused.is_some()) else {
            return Ok(());
        };
        let step = match how.to_lowercase().as_str() {
            "into" => DebugStep::Into,
            "over" => DebugStep::Over,
            "out" => DebugStep::Out,
            "true" if std::mem::take(&mut debug.abort) => DebugStep::Stop,
            "true" if !debug.trace_stack.is_empty() => DebugStep::Into,
            "true" => DebugStep::Continue,
            "false" | "" => {
                debug.go = None;
                return Ok(());
            }
            _ => {
                return Err(XtError::new(format!(
                    "the traceReturn can be true, false, into, over, or out, not \"{how}\""
                )))
            }
        };
        self.debug_go(step)
    }

    /// How many handlers belong to a paused script: an error, or `exit to
    /// top`, in one of the debugger's handlers ends only those above them.
    /// 0 while none is paused.
    pub(super) fn debug_floor(&self) -> usize {
        let paused = self.debug.as_ref().and_then(|d| d.paused.as_ref());
        paused.map_or(0, |p| p.depth)
    }

    /// DBG-4: a script is paused, and this object isn't the debugger's, so
    /// what happens to it is left alone.
    pub(super) fn debug_holds_back(&self, target: ObjId) -> bool {
        self.debug_floor() > 0 && !self.is_debuggers(target)
    }

    fn is_debuggers(&self, object: ObjId) -> bool {
        let Some(debug) = &self.debug else {
            return false;
        };
        let name = |s| self.world.get_prop(s, "name").unwrap_or_default();
        let Some(stack) = self.world.stack_of(object) else {
            return false;
        };
        let name = name(stack).to_lowercase();
        let plain = name.trim_end_matches(|c: char| c.is_ascii_digit());
        let plain = plain.strip_suffix(' ').unwrap_or(&name);
        debug.stacks.iter().any(|s| *s == name || *s == plain)
    }

    /// DBG-15: tell the debugger, if anything there listens.
    fn tell_debugger(&mut self, message: &str, args: Vec<Value>) -> Result<(), XtError> {
        let names = self.debug.iter().flat_map(|d| &d.stacks);
        let found = names.filter_map(|n| self.world.lookup_ref(&format!("stack \"{n}\"")).ok());
        let found: Vec<ObjId> = found.collect();
        if let Some(stack) = found.first() {
            return self.send_message_args(*stack, message, args, true);
        }
        // None is open yet: the library's own, which makes the palette.
        match self.library.get(&message.to_lowercase()) {
            Some(handler) => {
                let handler = Rc::clone(handler);
                self.push_handler_frame(handler, args, None, None, false)
            }
            None => Ok(()),
        }
    }

    /// While a script is paused and the debugger's handlers have ended: what
    /// is still due for the IDE's own stacks. `None` when a handler is to run
    /// now.
    pub(super) fn paused_turn(&mut self, host: &mut dyn Host) -> Result<Option<Status>, XtError> {
        if let Some(stack) = self.pending_close.take() {
            if self.passed_out.take().as_deref() == Some("closestackrequest") {
                self.close_window(stack);
            }
            return Ok(None);
        }
        let now = host.now();
        // Only theirs: `earliest_timer` leaves the others out (DBG-4).
        let Some(next) = self.earliest_timer() else {
            self.debug_wait = None;
            return Ok(Some(Status::AtBreakpoint));
        };
        if self.timers[next].due > now {
            self.debug_wait = Some(self.timers[next].due - now);
            return Ok(Some(Status::AtBreakpoint));
        }
        let timer = self.timers.remove(next);
        self.send_timer(timer)?;
        Ok(None)
    }

    /// While a script is paused: how long until a message sent `in` some
    /// time is due for one of the debugger's stacks, when `run` is wanted.
    pub fn debug_wait(&self) -> Option<Duration> {
        self.debug_wait.filter(|_| self.is_paused())
    }

    /// Before each instruction while debugging is on: pause here? Gives the
    /// status to answer the host with, or `None` to run the instruction.
    pub(super) fn debug_turn(&mut self) -> Result<Option<Status>, XtError> {
        let status = self.debug_step();
        let debug = self.debug.as_mut();
        if status == Some(Status::AtBreakpoint) {
            if debug.is_some_and(|d| std::mem::take(&mut d.news)) {
                let places = self.debug_places();
                let Some(place) = places.last() else {
                    return Ok(status);
                };
                let args = vec![
                    Value::from(place.handler.as_str()),
                    Value::from(place.line.to_string()),
                    Value::from(place.object.as_str()),
                    Value::from(place.behavior.as_deref().unwrap_or_default()),
                ];
                self.tell_debugger("traceBreak", args)?;
            }
        } else if self.frames.is_empty() && debug.is_some_and(|d| std::mem::take(&mut d.told)) {
            self.tell_debugger("traceDone", Vec::new())?;
        }
        Ok(status)
    }

    fn debug_step(&mut self) -> Option<Status> {
        let depth = self.frames.len();
        let floor = self.debug_floor();
        // Most of the time there is nothing to look for but `breakpoint`:
        // the IDE always has debugging on, so this is kept quick.
        if let (Some(debug), Some(frame)) = (&self.debug, self.frames.last()) {
            let quiet = debug.paused.is_none()
                && debug.until == Until::Breakpoint
                && debug.breakpoints.is_empty()
                && !debug.skip;
            if quiet && !matches!(frame.handler.code.get(frame.pc), Some(Op::Breakpoint)) {
                return None;
            }
        }
        if floor > 0 {
            if depth > floor {
                return None; // one of the debugger's own handlers
            }
            let Some(step) = self.debug.as_mut()?.go.take() else {
                // DBG-5: drawn, and with the arrow, whatever the paused
                // script or the debugger's handlers had locked.
                self.drop_locks();
                self.hints.remove("lockcursor");
                self.hints.remove("cursor");
                return Some(Status::AtBreakpoint);
            };
            self.debug_resume();
            if step == DebugStep::Stop {
                // DBG-9: also a script that can't be interrupted.
                self.abort();
                return None;
            }
            let debug = self.debug.as_mut()?;
            debug.skip = true;
            debug.until = match step {
                DebugStep::Into => Until::NextLine,
                DebugStep::Over => Until::LineAt(depth),
                DebugStep::Out => Until::LineBelow(depth),
                DebugStep::Continue | DebugStep::Stop => Until::Breakpoint,
            };
        }
        let Some(frame) = self.frames.last() else {
            // Everything has ended: a step isn't carried over into whatever
            // event comes next.
            self.debug.as_mut()?.until = Until::Breakpoint;
            return None;
        };
        // DBG-6: not in the library, in a part's definition, in code run by
        // `do`, or in the debugger's own stacks.
        let handler = Rc::clone(&frame.handler);
        if handler.trusted || handler.part.is_some() || frame.borrows {
            return None;
        }
        let (script, me) = (frame.script_of.or(frame.me), frame.me);
        let frame = self.frames.last_mut()?;
        let at = frame.pc;
        // From 1, as an editor counts; the engine counts from 0.
        let line = handler.lines.get(at)? + 1;
        // A line begins where its first statement does. Coming to the same
        // one again, in a loop of a single line, begins it again.
        frame.debug_back |= at < frame.debug_at;
        frame.debug_at = at;
        let start = handler.starts.binary_search_by_key(&at, |s| s.at).ok();
        let begins = start.is_some_and(|i| {
            let again = frame.debug_back && !handler.starts[i].polls;
            frame.debug_back = false;
            line != std::mem::replace(&mut frame.debug_line, line) || again
        });
        let debug = self.debug.as_mut()?;
        if std::mem::take(&mut debug.skip) {
            return None;
        }
        let stepped = match debug.until {
            Until::Breakpoint => false,
            Until::NextLine => true,
            Until::LineAt(d) => depth <= d,
            Until::LineBelow(d) => depth < d,
        };
        let here = matches!(handler.code.get(at), Some(Op::Breakpoint));
        if (here || (begins && (stepped || self.has_breakpoint(script, line))))
            && !me.is_some_and(|me| self.is_debuggers(me))
        {
            self.debug_pause();
            return Some(Status::AtBreakpoint);
        }
        None
    }

    /// DBG-10: a breakpoint on this line, or above it with no line that runs
    /// between them (an empty line, a comment).
    fn has_breakpoint(&self, script: Option<ObjId>, line: usize) -> bool {
        let lines = script.and_then(|id| {
            let breakpoints = &self.debug.as_ref()?.breakpoints;
            Some((breakpoints.get(&id)?, self.world.get(id)?))
        });
        let Some((breakpoints, object)) = lines else {
            return false;
        };
        let Some(&nearest) = breakpoints.range(..=line).next_back() else {
            return false;
        };
        nearest == line
            || !object.handlers.values().any(|h| {
                let mut starts = h.starts.iter().map(|s| h.lines[s.at] + 1);
                starts.any(|l| (nearest..line).contains(&l))
            })
    }

    fn debug_pause(&mut self) {
        let hint = |name| (name, self.hints.get(name).cloned());
        let pause = Pause {
            depth: self.frames.len(),
            result: self.result.clone(),
            default_stack: self.world.current_stack,
            open: self.world.open.clone(),
            lock_screen: self.lock_screen,
            lock_messages: self.lock_messages,
            hints: KEPT_HINTS.into_iter().map(hint).collect(),
            held_menus: self.held_menus.clone(),
            error_locker: self.error_locker,
            selection: self.selection,
            focused: self.focused,
            last_event: self.last_event.clone(),
            passed_out: self.passed_out.clone(),
            mouse_clicked: self.mouse_clicked,
            rng: self.rng,
        };
        if let Some(debug) = &mut self.debug {
            debug.paused = Some(pause);
            (debug.news, debug.told) = (true, true);
            debug.context = None;
            debug.until = Until::Breakpoint;
            debug.go = None;
        }
        self.drop_locks();
        self.hints.remove("lockcursor");
        self.hints.remove("cursor");
    }

    /// DBG-5: everything as the paused script left it.
    fn debug_resume(&mut self) {
        let Some(pause) = self.debug.as_mut().and_then(|d| d.paused.take()) else {
            return;
        };
        self.result = pause.result;
        let now = std::mem::take(&mut self.world.open);
        let mut open = pause.open;
        open.retain(|s| now.contains(s));
        let new: Vec<ObjId> = now.into_iter().filter(|s| !open.contains(s)).collect();
        open.extend(new);
        self.world.open = open;
        if let Some(stack) = pause.default_stack {
            if self.world.current_stack != Some(stack) && self.world.get(stack).is_some() {
                self.world.set_default(stack);
            }
        }
        self.lock_screen = pause.lock_screen;
        self.lock_messages = pause.lock_messages;
        for (name, value) in pause.hints {
            match value {
                Some(value) => self.hints.insert(name.to_string(), value),
                None => self.hints.remove(name),
            };
        }
        self.held_menus = pause.held_menus;
        self.error_locker = pause.error_locker;
        if self.selection != pause.selection {
            self.selection = pause.selection;
            self.selection_seq += 1;
        }
        self.focused = pause.focused;
        self.last_event = pause.last_event;
        self.passed_out = pause.passed_out;
        self.mouse_clicked = pause.mouse_clicked;
        self.rng = pause.rng;
    }

    /// Command-period while a script is paused stops it, as Stop does.
    pub(super) fn debug_stop(&mut self) -> bool {
        if self.debug_floor() == 0 {
            return false;
        }
        self.abort(); // the debugger's own handlers, if any run
        self.debug_go(DebugStep::Stop).is_ok()
    }
}
