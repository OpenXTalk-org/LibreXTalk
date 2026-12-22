//! Subscribing to changes (PUB-1 to PUB-5): a stack that shows something
//! about others, such as a palette, is told once when it has changed, so it
//! neither asks again and again nor is named by whatever makes the change.
//!
//! The engine doesn't report each change as it is made. When a script has
//! finished, it compares what its own topics are about with how it was the
//! last time; only topics somebody subscribes to are looked at.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use crate::objects::{ObjId, World};
use crate::value::Value;

/// The topics the engine publishes itself.
pub const ENGINE_TOPICS: &[&str] = &[
    "selection",
    "properties",
    "objects",
    "stacks",
    "scripts",
    "tool",
    // PUB-6: where each window is, its size, whether it is shown or
    // minimized, and which stacks are in memory and open.
    "windows",
    // PUB-7: the text selected in a field, or the insertion point.
    "textselection",
];

/// How often one subscriber may be told before the script that started it
/// all counts as over. Two palettes that each change what the other shows
/// would otherwise never stop.
const MOST_TURNS: u8 = 3;

struct Subscription {
    who: ObjId,
    topic: String,
    message: String,
    /// The version of the topic it was last told of.
    seen: u64,
    turns: u8,
}

#[derive(Default)]
struct Topic {
    version: u64,
    /// What it was published with; empty for the engine's own.
    value: Value,
    /// How the engine's own topic was when last compared.
    state: u64,
}

#[derive(Default)]
pub struct Topics {
    subscriptions: Vec<Subscription>,
    topics: HashMap<String, Topic>,
    /// The world's revision when the topics were last compared.
    revision: u64,
    /// Who is being told now: changes made meanwhile are its own.
    telling: Option<ObjId>,
}

/// What besides the objects the engine's topics are about.
pub struct Around<'a> {
    pub tool: &'a str,
    pub scripts: u64,
    /// The field and the characters selected in it (PUB-7).
    pub text: Option<(ObjId, usize, usize)>,
}

impl Topics {
    /// Subscribing again only changes the message.
    pub fn subscribe(
        &mut self,
        who: ObjId,
        topic: &str,
        message: &str,
        world: &World,
        around: &Around,
    ) {
        let topic = topic.to_lowercase();
        if !self.has(&topic) {
            // From now on: what changed earlier is no news.
            let state = state_of(&topic, world, around);
            self.topics.entry(topic.clone()).or_default().state = state;
        }
        let seen = self.topics.get(&topic).map_or(0, |t| t.version);
        self.unsubscribe(who, &topic);
        self.subscriptions.push(Subscription {
            who,
            topic,
            message: message.to_string(),
            seen,
            turns: 0,
        });
    }

    pub fn unsubscribe(&mut self, who: ObjId, topic: &str) {
        self.subscriptions
            .retain(|s| s.who != who || !s.topic.eq_ignore_ascii_case(topic));
    }

    /// Forget every subscription of these objects: their stack has closed.
    pub fn forget(&mut self, gone: impl Fn(ObjId) -> bool) {
        self.subscriptions.retain(|s| !gone(s.who));
    }

    fn has(&self, topic: &str) -> bool {
        self.subscriptions.iter().any(|s| s.topic == topic)
    }

    /// Does anything subscribe to this topic? Then a change of it must run
    /// something, even where no handler hears the event (PUB-7).
    pub fn wanted(&self, topic: &str) -> bool {
        self.has(&topic.to_lowercase())
    }

    /// A script's own topic. With no subscriber nothing is kept.
    pub fn publish(&mut self, topic: &str, value: Value) {
        let topic = topic.to_lowercase();
        if !self.has(&topic) {
            return;
        }
        let t = self.topics.entry(topic.clone()).or_default();
        t.version += 1;
        t.value = value;
        self.own_change(&topic);
    }

    /// Whoever is being told doesn't hear of what it changes itself.
    fn own_change(&mut self, topic: &str) {
        let version = self.topics.get(topic).map_or(0, |t| t.version);
        for s in &mut self.subscriptions {
            if Some(s.who) == self.telling && s.topic == topic {
                s.seen = version;
            }
        }
    }

    /// Compare the engine's topics with how they were.
    fn compare(&mut self, world: &World, around: &Around) {
        let touched = world.revision != self.revision;
        self.revision = world.revision;
        for topic in ENGINE_TOPICS {
            // These two read many objects, so only when one may have changed.
            let costly = matches!(*topic, "objects");
            if !self.has(topic) || (costly && !touched) {
                continue;
            }
            let state = state_of(topic, world, around);
            let t = self.topics.entry(topic.to_string()).or_default();
            if t.state != state {
                t.state = state;
                t.version += 1;
                self.own_change(topic);
            }
        }
    }

    /// Is anybody being told, so that its handler has just ended?
    pub fn is_telling(&self) -> bool {
        self.telling.is_some()
    }

    /// Who to tell next, with the message and what to send with it; `None`
    /// when everybody who can be seen knows.
    pub fn next(&mut self, world: &World, around: &Around) -> Option<(ObjId, String, Vec<Value>)> {
        if self.subscriptions.is_empty() {
            self.telling = None;
            return None;
        }
        self.forget(|who| world.get(who).is_none());
        self.compare(world, around);
        self.telling = None;
        let versions: HashMap<&str, u64> = self
            .topics
            .iter()
            .map(|(name, t)| (name.as_str(), t.version))
            .collect();
        let news = |s: &Subscription| versions.get(s.topic.as_str()).copied().unwrap_or(0) > s.seen;
        let found = self
            .subscriptions
            .iter()
            .find(|s| news(s) && s.turns < MOST_TURNS && can_be_seen(world, s.who));
        let Some(first) = found else {
            for s in &mut self.subscriptions {
                s.turns = 0;
            }
            return None;
        };
        let (who, message) = (first.who, first.message.clone());
        let own_topic = !ENGINE_TOPICS.contains(&first.topic.as_str());
        let topic = first.topic.clone();
        // The engine's topics that changed together are one message.
        let mut told = Vec::new();
        for s in &mut self.subscriptions {
            let version = versions.get(s.topic.as_str()).copied().unwrap_or(0);
            let together = s.topic == topic
                || (!own_topic
                    && ENGINE_TOPICS.contains(&s.topic.as_str())
                    && s.message == message);
            if s.who == who && version > s.seen && together {
                s.seen = version;
                s.turns += 1;
                told.push(s.topic.clone());
            }
        }
        let mut args = vec![Value::from(told.join(","))];
        if own_topic {
            args.extend(self.topics.get(&topic).map(|t| t.value.clone()));
        }
        self.telling = Some(who);
        Some((who, message, args))
    }
}

/// Is the object's stack open, shown, and not minimized? One that isn't is
/// told when it is shown again.
fn can_be_seen(world: &World, who: ObjId) -> bool {
    world.stack_of(who).is_some_and(|stack| {
        world.open.contains(&stack)
            && !world.is_iconic(stack)
            && world.get_prop(stack, "visible").is_ok_and(|v| v != "false")
    })
}

/// A number for how a topic of the engine's is now; 0 for any other.
fn state_of(topic: &str, world: &World, around: &Around) -> u64 {
    let mut h = DefaultHasher::new();
    match topic {
        "selection" => world.selected.hash(&mut h),
        "tool" => around.tool.hash(&mut h),
        "scripts" => around.scripts.hash(&mut h),
        "textselection" => around.text.hash(&mut h),
        "windows" => {
            world.open.hash(&mut h);
            for stack in &world.stacks {
                stack.hash(&mut h);
                for prop in ["name", "rect", "visible"] {
                    if let Ok(value) = world.get_prop(*stack, prop) {
                        value.hash(&mut h);
                    }
                }
                world.is_iconic(*stack).hash(&mut h);
            }
        }
        "stacks" => {
            world.open.hash(&mut h);
            world.top_stack().hash(&mut h);
        }
        "properties" => {
            for id in &world.selected {
                id.hash(&mut h);
                if let Some(object) = world.get(*id) {
                    // A map has no order of its own: add up its entries.
                    let each = object.props.iter().map(|(name, value)| {
                        let mut one = DefaultHasher::new();
                        name.hash(&mut one);
                        hash_value(value, &mut one);
                        one.finish()
                    });
                    each.fold(0, u64::wrapping_add).hash(&mut h);
                }
            }
        }
        "objects" => {
            for stack in &world.stacks {
                hash_tree(world, *stack, &mut h);
            }
        }
        _ => return 0,
    }
    h.finish()
}

fn hash_value(value: &Value, h: &mut DefaultHasher) {
    match value {
        Value::Array(_) => format!("{value:?}").hash(h),
        other => other.text().hash(h),
    }
}

/// An object, its name, and what it holds, in order.
fn hash_tree(world: &World, id: ObjId, h: &mut DefaultHasher) {
    let Some(object) = world.get(id) else { return };
    id.hash(h);
    if let Some(name) = object.props.get("name") {
        name.text().hash(h);
    }
    object.children.len().hash(h);
    for child in &object.children {
        // A shared group is on each of its cards (OBJ-33): its parts once.
        if world.get(*child).is_some_and(|c| c.parent == Some(id)) {
            hash_tree(world, *child, h);
        } else {
            child.hash(h);
        }
    }
}
