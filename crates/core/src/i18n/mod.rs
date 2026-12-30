//! The words the engine gives a client.
//!
//! Every word a client shows comes from the engine: its own words from a
//! message catalog, the cards' words from the cards.
//!
//! - **Messages.** A [Fluent](https://projectfluent.org) catalog of messages
//!   keyed by id (`en/*.ftl` next to this module, one file per topic).
//!   Engine code never writes a player-facing word itself; it asks for a
//!   message with [`tr!`](crate::i18n::tr) (rendered now) or
//!   [`msg!`](crate::i18n::msg) (a [`Message`] to keep, in the log or a
//!   refusal, and render when shown), with the values it needs:
//!   `tr!("turn-mark-combats", count = 2)` is "+2 combat".
//! - **Card text.** Card names, the cards' rules text and subtypes are the
//!   cards' own words, from the official printings; engine code passes them
//!   through [`card_name`], [`card_text`], [`type_line`] and [`subtype`] (or
//!   as [`Arg::Name`] / [`Arg::CardText`] values).
//!
//! A message's values ([`Arg`]) are numbers, words already rendered, card
//! names and text and other messages. Fluent selectors pick plural forms and
//! variants from them, and `AN($x)` puts "a" or "an" before one, so a string
//! a client shows is always one whole message: never two side by side, never a
//! message with words added around it in code.
//!
//! [`marking_words`] is a test aid: every message and every piece of card
//! text wrapped in `⟦…⟧`, so a test can tell a string that came whole from
//! here from one put together outside.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The message catalog: the topic files of `en/`, in one text.
pub const ENGLISH: &str = concat!(
    include_str!("en/common.ftl"),
    "\n",
    include_str!("en/turn.ftl"),
    "\n",
    include_str!("en/describe.ftl"),
    "\n",
    include_str!("en/decisions.ftl"),
    "\n",
    include_str!("en/queries.ftl"),
    "\n",
    include_str!("en/view.ftl"),
    "\n",
    include_str!("en/effects.ftl"),
    "\n",
    include_str!("en/errors.ftl"),
    "\n",
    include_str!("en/log.ftl"),
    "\n",
);

/// A value a message is formatted with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum Arg {
    Number(i64),
    /// Words already rendered, or data shown as it is (a player's name, a
    /// mana cost's symbols).
    Text(String),
    /// A card's or token's name (`card_name`).
    Name(String),
    /// A piece of a card's rules text (`card_text`).
    CardText(String),
    /// A player's name (`player_name`).
    PlayerName(String),
    /// A subtype ("Elf"), or several in a row ("Goblin Soldier")
    /// (`subtype`).
    Subtype(String),
    /// The name of a card not every player knew when the log
    /// named it (`GameState::name_arg`): shown like `Name`, but the view of
    /// a player who isn't in `known_to` says "a card" instead
    /// (`GameState::view_for`). `object` is what it was called then, for a
    /// later reveal in the same `apply` to name it to everyone.
    HiddenName {
        name: String,
        known_to: Vec<crate::ids::PlayerId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        object: Option<crate::ids::ObjectId>,
    },
    /// Another message.
    Message(Message),
}

impl Arg {
    /// A card's or token's name.
    pub fn name(name: impl Into<String>) -> Arg {
        Arg::Name(name.into())
    }

    /// A piece of a card's rules text.
    pub fn card_text(text: impl Into<String>) -> Arg {
        Arg::CardText(text.into())
    }

    /// A subtype.
    pub fn subtype(subtype: impl Into<String>) -> Arg {
        Arg::Subtype(subtype.into())
    }

    /// The value as Fluent formats it.
    fn fluent(&self) -> FluentValue<'static> {
        match self {
            Arg::Number(n) => FluentValue::from(*n),
            Arg::Text(s) => FluentValue::from(s.clone()),
            Arg::Name(s) | Arg::HiddenName { name: s, .. } => FluentValue::from(card_name(s)),
            Arg::CardText(s) => FluentValue::from(card_text(s)),
            Arg::PlayerName(s) => FluentValue::from(player_name(s)),
            Arg::Subtype(s) => FluentValue::from(subtype(s)),
            Arg::Message(m) => FluentValue::from(m.render()),
        }
    }
}

macro_rules! number_arg {
    ($($t:ty),*) => {$(
        impl From<$t> for Arg {
            fn from(n: $t) -> Arg {
                Arg::Number(n as i64)
            }
        }
    )*};
}
number_arg!(i32, i64, u8, u32, u64, usize);

impl From<String> for Arg {
    fn from(s: String) -> Arg {
        Arg::Text(s)
    }
}

impl From<&String> for Arg {
    fn from(s: &String) -> Arg {
        Arg::Text(s.clone())
    }
}

impl From<&str> for Arg {
    fn from(s: &str) -> Arg {
        Arg::Text(s.to_string())
    }
}

impl From<Message> for Arg {
    fn from(m: Message) -> Arg {
        Arg::Message(m)
    }
}

/// A message to keep and render when shown (a log entry, why an action was
/// refused): its id in the catalog and its values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Message {
    pub key: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, Arg>,
}

/// How a message reads from JSON: as itself, or as plain text (a log line
/// or a reason saved before messages existed), which shows as it is.
#[derive(Deserialize)]
#[serde(untagged)]
enum MessageRepr {
    Message {
        key: String,
        #[serde(default)]
        args: BTreeMap<String, Arg>,
    },
    Text(String),
}

impl<'de> Deserialize<'de> for Message {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Message, D::Error> {
        Ok(match MessageRepr::deserialize(d)? {
            MessageRepr::Message { key, args } => Message { key, args },
            MessageRepr::Text(text) => Message::text(text),
        })
    }
}

impl Message {
    /// This message with each of its texts, those of the messages in it too,
    /// that `with` has something for replaced by that.
    pub(crate) fn with_texts(mut self, with: &dyn Fn(&str) -> Option<Arg>) -> Message {
        for arg in self.args.values_mut() {
            match arg {
                Arg::Text(text) => {
                    if let Some(other) = with(text) {
                        *arg = other;
                    }
                }
                Arg::Message(m) => *m = m.clone().with_texts(with),
                Arg::Number(_)
                | Arg::Name(_)
                | Arg::CardText(_)
                | Arg::PlayerName(_)
                | Arg::Subtype(_)
                | Arg::HiddenName { .. } => {}
            }
        }
        self
    }

    /// Message `key` with `args`.
    pub fn new(key: &str, args: Vec<(&str, Arg)>) -> Message {
        Message {
            key: key.to_string(),
            args: args.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        }
    }

    /// Text shown as it is: only for text from before messages existed (an
    /// old save's log), never for new words.
    pub fn text(text: impl Into<String>) -> Message {
        Message::new("verbatim", vec![("text", Arg::Text(text.into()))])
    }

    /// The message in words.
    pub fn render(&self) -> String {
        let args: Vec<(&str, Arg)> = self
            .args
            .iter()
            .map(|(k, v)| (k.as_str(), v.clone()))
            .collect();
        message(&self.key, &args)
    }
}

impl std::fmt::Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render())
    }
}

thread_local! {
    static MARKING: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` with every message and every piece of card text wrapped in
/// `⟦…⟧` (the module doc), for tests that check every word a client shows
/// comes from here.
pub fn marking_words<R>(f: impl FnOnce() -> R) -> R {
    let _restore = Restore(&MARKING, MARKING.replace(true));
    f()
}

/// Puts a thread's setting back when dropped (also if the code it was set
/// for panics).
struct Restore(&'static std::thread::LocalKey<Cell<bool>>, bool);
impl Drop for Restore {
    fn drop(&mut self) {
        self.0.set(self.1);
    }
}

thread_local! {
    static WORDLESS: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` putting nothing in words: every message, name and card text it
/// asks for is empty. For a caller that reads only the rest of an answer (a
/// search through many positions): the words are most of the work of some
/// queries. Everything else in the answer is the same.
pub fn without_words<R>(f: impl FnOnce() -> R) -> R {
    let _restore = Restore(&WORDLESS, WORDLESS.replace(true));
    f()
}

/// Runs `f` putting everything in words again, within [`without_words`]: for
/// the part of a search whose words are kept.
pub(crate) fn with_words<R>(f: impl FnOnce() -> R) -> R {
    let _restore = Restore(&WORDLESS, WORDLESS.replace(false));
    f()
}

/// Whether it's within [`without_words`].
pub(crate) fn wordless() -> bool {
    WORDLESS.get()
}

/// `text`, a whole piece of what this module gives, marked within
/// [`marking_words`].
fn marked(text: String) -> String {
    if MARKING.get() {
        format!("⟦{text}⟧")
    } else {
        text
    }
}

/// Message `key`, formatted with `args`. Use it
/// through [`tr!`](crate::i18n::tr).
pub fn message(key: &str, args: &[(&str, Arg)]) -> String {
    try_message(key, args).unwrap_or_else(|| {
        // Every message the engine asks for is in the catalog
        // (`tests/cards/words.rs` checks the source).
        debug_assert!(false, "no message {key:?} (or it fails to format)");
        key.to_string()
    })
}

/// Message `key`, formatted with `args`, or `None` when there's no such
/// message: for one whose id is made from data (a named counter's).
pub fn try_message(key: &str, args: &[(&str, Arg)]) -> Option<String> {
    if wordless() {
        return Some(String::new());
    }
    // Values first: rendering one may render messages itself.
    let mut fluent = FluentArgs::new();
    for (name, value) in args {
        fluent.set(*name, value.fluent());
    }
    let catalog = catalog();
    let pattern = catalog.get_message(key)?.value()?;
    // A value the message names that isn't given is an error.
    let mut errors = vec![];
    let text = catalog.format_pattern(pattern, Some(&fluent), &mut errors);
    errors.is_empty().then(|| marked(text.into_owned()))
}

/// Rule 708.5: what a face-down spell is called where players read it.
pub const NAME_FACE_DOWN_SPELL: &str = "a face-down spell";
/// Rule 708.5: what a face-down permanent is called.
pub const NAME_FACE_DOWN_CREATURE: &str = "a face-down creature";
/// Rules 708.2 / 708.5: what one that's a land is called.
pub const NAME_FACE_DOWN_LAND: &str = "a face-down land";
/// Rule 708.5: what a face-down card in another zone is called.
pub const NAME_FACE_DOWN_CARD: &str = "a face-down card";
/// The name of a card whose identity isn't known (`CardDefinition::unknown`).
pub const NAME_UNKNOWN_CARD: &str = "Unknown card";
/// The name of the object in the command zone that holds the abilities an
/// effect gives a player until end of turn (`zones::grant_player_abilities`).
pub const NAME_PLAYER_EFFECTS: &str = "Until end of turn";

/// The names the engine gives objects whose name no player may see or that
/// have none, kept as data like any name (an object's, a log entry's
/// value) and shown through their messages: (name, message id).
const ENGINE_NAMES: &[(&str, &str)] = &[
    // Rules 707.2 / 708.2: a copy of a face-down permanent has no name.
    ("", "name-nameless"),
    (NAME_FACE_DOWN_SPELL, "name-face-down-spell"),
    (NAME_FACE_DOWN_CREATURE, "name-face-down-creature"),
    (NAME_FACE_DOWN_LAND, "name-face-down-land"),
    (NAME_FACE_DOWN_CARD, "name-face-down-card"),
    (NAME_UNKNOWN_CARD, "name-unknown-card"),
    (NAME_PLAYER_EFFECTS, "name-player-effects"),
];

/// A card's or token's name as shown: one of the engine's own names
/// (`ENGINE_NAMES`) through its message, any other as it is.
pub fn card_name(name: &str) -> String {
    if let Some((_, key)) = ENGINE_NAMES.iter().find(|(engines, _)| *engines == name) {
        return message(key, &[]);
    }
    card_text(name)
}

/// What a token is called before the word "token" ("a Goblin Soldier token",
/// "a Mowu token"): its name, or its subtypes if that's all its name says
/// (rule 111.4); "nameless" without one.
pub(crate) fn token_kind(token: &crate::card::CardDefinition) -> Arg {
    match token.name.strip_suffix(" Token") {
        Some(types) if types == token.subtypes.join(" ") => Arg::subtype(types),
        None if token.name.is_empty() => msg!("name-nameless-token").into(),
        _ => Arg::name(token.name.clone()),
    }
}

/// A player's name as shown: a name someone gave the player as it is; the
/// engine's default names ("Player 1", `GameConfig::two_player`,
/// `Scenario`) through their message.
pub fn player_name(name: &str) -> String {
    if wordless() {
        return String::new();
    }
    match name
        .strip_prefix("Player ")
        .and_then(|n| n.parse::<u32>().ok())
    {
        Some(number) if name == format!("Player {number}") => {
            message("player-default-name", &[("number", Arg::from(number))])
        }
        _ => name.to_string(),
    }
}

/// A piece of a card's own words (an ability's text, a keyword line, a
/// mode), as shown: as printed.
pub fn card_text(text: &str) -> String {
    if wordless() {
        return String::new();
    }
    marked(text.to_string())
}

/// A subtype ("Elf"), or several in a row ("Goblin Soldier"), as shown.
pub fn subtype(subtype: &str) -> String {
    card_text(subtype)
}

/// A card's type line ("Creature — Elf Druid"), as shown.
pub fn type_line(line: &str) -> String {
    card_text(line)
}

/// A message in words, now: `tr!("key")`, or with values,
/// `tr!("key", count = n, card = Arg::name(name))` (each name is the
/// message's `$name`; a value is anything an [`Arg`] is made from).
macro_rules! tr {
    ($key:literal) => {
        $crate::i18n::message($key, &[])
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::message(
            $key,
            &[$((stringify!($name), $crate::i18n::Arg::from($value))),+],
        )
    };
}
pub(crate) use tr;

/// A [`Message`] to keep and render later: `msg!("key")`, or with values
/// like [`tr!`](crate::i18n::tr).
macro_rules! msg {
    ($key:literal) => {
        $crate::i18n::Message::new($key, vec![])
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::Message::new(
            $key,
            vec![$((stringify!($name), $crate::i18n::Arg::from($value))),+],
        )
    };
}
pub(crate) use msg;

/// The indefinite article `words` take, by how they sound: "an Elf", "a
/// Unicorn", "an hour counter", "an 18".
fn article(words: &str) -> &'static str {
    let words = words.trim_start_matches(|c: char| !c.is_alphanumeric());
    let words = words.to_lowercase();
    let starts = |with: &[&str]| with.iter().any(|w| words.starts_with(w));
    // An "x" by itself, as in "X counters", is said "ex".
    let first = words.split(|c: char| !c.is_alphanumeric()).next();
    let number = first.filter(|w| w.chars().all(|c| c.is_ascii_digit()));
    let vowel = match number {
        Some(n) => n.starts_with('8') || n == "11" || n == "18",
        None if starts(&["uni", "use", "usu", "utr", "eu", "ewe", "one", "once"]) => false,
        None => first == Some("x") || starts(&["a", "e", "i", "o", "u", "hour", "honor", "heir"]),
    };
    if vowel { "an" } else { "a" }
}

/// The catalog, parsed once.
fn catalog() -> &'static FluentBundle<FluentResource> {
    static CATALOG: OnceLock<FluentBundle<FluentResource>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let resource = FluentResource::try_new(ENGLISH.to_string())
            .unwrap_or_else(|(_, e)| panic!("the message catalog doesn't parse: {e:?}"));
        let mut bundle = FluentBundle::new_concurrent(vec![unic_langid::langid!("en")]);
        // The words exactly as written: no Unicode isolation marks around
        // values.
        bundle.set_use_isolating(false);
        bundle
            .add_function("AN", |values, _| {
                let words = match values {
                    [FluentValue::String(words)] => words.to_string(),
                    [FluentValue::Number(number)] => number.as_string().into_owned(),
                    _ => return FluentValue::Error,
                };
                FluentValue::from(format!("{} {words}", article(&words)))
            })
            .expect("the only function of this name");
        bundle
            .add_resource(resource)
            .unwrap_or_else(|e| panic!("the message catalog names a message twice: {e:?}"));
        bundle
    })
}
