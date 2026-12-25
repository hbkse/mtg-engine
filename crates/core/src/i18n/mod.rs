//! Localization: the words the engine gives a client, by language.
//!
//! Every word a client shows comes from the engine, and every
//! such word comes from a language pack: the engine's own words from a
//! message catalog, the cards' words from card text.
//!
//! - **Messages.** A [Fluent](https://projectfluent.org) catalog of messages
//!   keyed by id, English built in (`en/*.ftl` next to this module, one file
//!   per topic). Engine code never writes a player-facing word itself; it
//!   asks for a message with [`tr!`](crate::i18n::tr) (rendered now, in this
//!   thread's language) or [`msg!`](crate::i18n::msg) (a [`Message`] to
//!   keep — in the log, a refusal — and render when shown), with the values
//!   it needs: `tr!("turn-mark-combats", count = 2)` is "+2 combat".
//! - **Card text.** Card names, the cards' rules text and subtypes are the
//!   cards' own words, from the official printings: a pack maps each
//!   English name, type line, rules-text paragraph and subtype to the
//!   language's
//!   ([`Language::with_cards`]); engine code passes them through
//!   [`card_name`], [`card_text`], [`type_line`] and [`subtype`] (or as
//!   [`Arg::Name`] /
//!   [`Arg::CardText`] values). Anything a pack lacks stays English.
//!
//! A [`Language`] is both; a message it lacks, or fails to format, is taken
//! from English. Which language a call renders in is the calling thread's:
//! [`with_language`] runs a closure in one (English outside of any), so a
//! server can answer players in different languages at once and no query
//! takes a language argument.
//!
//! A message's values ([`Arg`]) are numbers, words already rendered, card
//! names and text (localized when rendered) and other messages. Fluent
//! selectors pick each language's plural forms and variants from them, and
//! each language orders a message's values its own way, so a string a
//! client shows is always one whole message: never two side by side, never
//! a message with words added around it in code.
//!
//! [`Language::pseudo`] is a test aid: English with every message and every
//! piece of card text wrapped in `⟦…⟧`, so a test can tell a string that
//! came whole from the pack from one put together outside it.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, OnceLock};

/// The English catalog, the source every other language translates: the
/// topic files of `en/`, in one text.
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

/// A language pack: a message catalog and card text for one language.
#[derive(Clone)]
pub struct Language(Arc<Catalog>);

struct Catalog {
    tag: String,
    /// `None` for English, which is always consulted last.
    bundle: Option<Arc<FluentBundle<FluentResource>>>,
    /// Message ids this catalog defines.
    keys: Vec<String>,
    cards: CardText,
    pseudo: bool,
}

/// The cards' words in a language, each keyed by its English original, and
/// the printings to show their images from (`Language::with_cards`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CardText {
    /// Card and token names (each face's, for a card with several).
    #[serde(default)]
    pub names: HashMap<String, String>,
    /// Paragraphs of rules text: an ability's text, a keyword line, a mode.
    #[serde(default)]
    pub text: HashMap<String, String>,
    /// Subtypes ("Elf").
    #[serde(default)]
    pub subtypes: HashMap<String, String>,
    /// Whole type lines ("Creature — Elf Druid").
    #[serde(default)]
    pub type_lines: HashMap<String, String>,
    /// A printing in the language to show each card's image from: oracle
    /// id → Scryfall card id (the display data's `scryfall`).
    #[serde(default)]
    pub images: HashMap<String, String>,
}

impl std::fmt::Debug for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Language").field(&self.0.tag).finish()
    }
}

impl Language {
    /// English, built in.
    pub fn english() -> Language {
        Language(Arc::new(Catalog {
            tag: "en".into(),
            bundle: None,
            keys: english().keys.clone(),
            cards: CardText::default(),
            pseudo: false,
        }))
    }

    /// The pseudo-language: English with every message and piece of card
    /// text wrapped in `⟦…⟧` (the module doc), for tests that check every
    /// word a client shows comes from the pack.
    pub fn pseudo() -> Language {
        Language(Arc::new(Catalog {
            tag: "en-x-pseudo".into(),
            bundle: None,
            keys: english().keys.clone(),
            cards: CardText::default(),
            pseudo: true,
        }))
    }

    /// A catalog from Fluent text, for the language `tag` (a BCP 47 tag
    /// such as "ja" or "pt-BR", which picks the plural rules). Errors list
    /// what in the text doesn't parse, or a message defined twice; a
    /// message the text lacks falls back to English.
    pub fn load(tag: &str, ftl: &str) -> Result<Language, Vec<String>> {
        let id: unic_langid::LanguageIdentifier = tag
            .parse()
            .map_err(|e| vec![format!("language tag {tag:?}: {e}")])?;
        let (bundle, keys) = bundle(id, ftl)?;
        Ok(Language(Arc::new(Catalog {
            tag: tag.into(),
            bundle: Some(Arc::new(bundle)),
            keys,
            cards: CardText::default(),
            pseudo: false,
        })))
    }

    /// This language with the cards' words from `json`, a [`CardText`]
    /// (`{"names": {..}, "text": {..}, "subtypes": {..}}`, each English →
    /// this language).
    pub fn with_cards(&self, json: &str) -> Result<Language, String> {
        let cards: CardText = serde_json::from_str(json).map_err(|e| e.to_string())?;
        Ok(self.with_card_text(cards))
    }

    /// This language with the cards' words `cards`.
    pub fn with_card_text(&self, cards: CardText) -> Language {
        let c = &self.0;
        Language(Arc::new(Catalog {
            tag: c.tag.clone(),
            bundle: c.bundle.clone(),
            keys: c.keys.clone(),
            cards,
            pseudo: c.pseudo,
        }))
    }

    /// The language's tag ("en", "ja").
    pub fn tag(&self) -> &str {
        &self.0.tag
    }

    /// The cards' words this language has.
    pub fn card_text(&self) -> &CardText {
        &self.0.cards
    }

    /// The English messages this catalog doesn't translate (it shows them
    /// in English), for a translator.
    pub fn missing_keys(&self) -> Vec<String> {
        let mine = &self.0.keys;
        english()
            .keys
            .iter()
            .filter(|k| !mine.contains(k))
            .cloned()
            .collect()
    }

    /// The messages this catalog defines that English doesn't (a typo or a
    /// message the engine no longer uses), for a translator.
    pub fn unknown_keys(&self) -> Vec<String> {
        let english = &english().keys;
        self.0
            .keys
            .iter()
            .filter(|k| !english.contains(k))
            .cloned()
            .collect()
    }
}

/// The `$values` each message of `ftl` names, by message id: for checking
/// a translation names only values English gives.
pub fn message_variables(ftl: &str) -> BTreeMap<String, BTreeSet<String>> {
    use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};
    fn pattern(p: &Pattern<&str>, out: &mut BTreeSet<String>) {
        for e in &p.elements {
            if let PatternElement::Placeable { expression } = e {
                expr(expression, out);
            }
        }
    }
    fn expr(e: &Expression<&str>, out: &mut BTreeSet<String>) {
        match e {
            Expression::Inline(i) => inline(i, out),
            Expression::Select { selector, variants } => {
                inline(selector, out);
                for v in variants {
                    pattern(&v.value, out);
                }
            }
        }
    }
    fn inline(i: &InlineExpression<&str>, out: &mut BTreeSet<String>) {
        match i {
            InlineExpression::VariableReference { id } => {
                out.insert(id.name.to_string());
            }
            InlineExpression::Placeable { expression } => expr(expression, out),
            InlineExpression::FunctionReference { arguments, .. } => {
                for a in &arguments.positional {
                    inline(a, out);
                }
            }
            _ => {}
        }
    }
    let resource = match fluent_syntax::parser::parse(ftl) {
        Ok(r) => r,
        Err((r, _)) => r,
    };
    let mut out = BTreeMap::new();
    for entry in &resource.body {
        if let Entry::Message(m) = entry {
            let mut vars = BTreeSet::new();
            if let Some(v) = &m.value {
                pattern(v, &mut vars);
            }
            out.insert(m.id.name.to_string(), vars);
        }
    }
    out
}

/// A value a message is formatted with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum Arg {
    Number(i64),
    /// Words already rendered, or data shown as it is (a player's name, a
    /// mana cost's symbols).
    Text(String),
    /// A card's or token's name, in English: shown in the language's
    /// (`card_name`).
    Name(String),
    /// A piece of a card's rules text, in English: shown in the
    /// language's (`card_text`).
    CardText(String),
    /// A player's name: shown as it is, or, for a name the engine gave
    /// ("Player 1"), in the language's words (`player_name`).
    PlayerName(String),
    /// A subtype ("Elf"), or several in a row ("Goblin Soldier"), in
    /// English: shown in the language's (`subtype`).
    Subtype(String),
    /// The name, in English, of a card not every player knew when the log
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

    /// The value as Fluent formats it, in this thread's language.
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
/// refused): its id in the catalog and its values. It renders in the
/// language of the thread showing it.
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

    /// The message in this thread's language.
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
    static CURRENT: RefCell<Option<Language>> = const { RefCell::new(None) };
}

/// Runs `f` with `language` as this thread's language, then restores the
/// one before (also if `f` panics).
pub fn with_language<R>(language: &Language, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<Language>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let before = self.0.take();
            CURRENT.with(|c| *c.borrow_mut() = before);
        }
    }
    let before = CURRENT.with(|c| c.borrow_mut().replace(language.clone()));
    let _restore = Restore(before);
    f()
}

/// Makes `language` this thread's language from now on, outside of any
/// `with_language` (a client showing one language, such as the wasm
/// bindings).
pub fn set_language(language: Language) {
    CURRENT.with(|c| *c.borrow_mut() = Some(language));
}

/// This thread's language (English unless set).
pub fn current() -> Language {
    CURRENT
        .with(|c| c.borrow().clone())
        .unwrap_or_else(Language::english)
}

thread_local! {
    static WORDLESS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` putting nothing in words: every message, name and card text it
/// asks for is empty. For a caller that reads only the rest of an answer (a
/// search through many positions): the words are most of the work of some
/// queries. Everything else in the answer is the same.
pub fn without_words<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            WORDLESS.set(self.0);
        }
    }
    let _restore = Restore(WORDLESS.replace(true));
    f()
}

/// Whether it's within [`without_words`].
pub(crate) fn wordless() -> bool {
    WORDLESS.get()
}

/// Runs `f` with this thread's catalog, if a language is set.
fn with_catalog<R>(f: impl FnOnce(Option<&Catalog>) -> R) -> R {
    CURRENT.with(|c| {
        let c = c.borrow();
        f(c.as_ref().map(|l| &*l.0))
    })
}

/// `text` as the pseudo-language marks a piece of the pack, when it's
/// this thread's language.
fn marked(pseudo: bool, text: String) -> String {
    if pseudo {
        format!("⟦{text}⟧")
    } else {
        text
    }
}

/// Message `key` in this thread's language, formatted with `args`. Use it
/// through [`tr!`](crate::i18n::tr).
pub fn message(key: &str, args: &[(&str, Arg)]) -> String {
    try_message(key, args).unwrap_or_else(|| {
        // Every message the engine asks for is in the English catalog
        // (`tests/cards/localization.rs` checks the source).
        debug_assert!(false, "no English message {key:?} (or it fails to format)");
        key.to_string()
    })
}

/// Message `key` in this thread's language, formatted with `args`, or
/// `None` when English has no such message either: for a message whose id
/// is made from data (a named counter's).
pub fn try_message(key: &str, args: &[(&str, Arg)]) -> Option<String> {
    if wordless() {
        return Some(String::new());
    }
    // Values first: rendering one may render messages itself.
    let mut fluent = FluentArgs::new();
    for (name, value) in args {
        fluent.set(*name, value.fluent());
    }
    with_catalog(|catalog| {
        let text = catalog
            .and_then(|c| c.bundle.as_ref())
            .and_then(|b| format(b, key, &fluent))
            .or_else(|| format(&english().bundle, key, &fluent))?;
        Some(marked(catalog.is_some_and(|c| c.pseudo), text))
    })
}

/// Whether this thread's language has its own words for the card text
/// `english` (so a part of it can't be shown alone: only the whole).
pub fn translates_card_text(english: &str) -> bool {
    with_catalog(|catalog| {
        catalog.is_some_and(|c| translate_text(&c.cards.text, english).is_some())
    })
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
    (NAME_FACE_DOWN_SPELL, "name-face-down-spell"),
    (NAME_FACE_DOWN_CREATURE, "name-face-down-creature"),
    (NAME_FACE_DOWN_LAND, "name-face-down-land"),
    (NAME_FACE_DOWN_CARD, "name-face-down-card"),
    (NAME_UNKNOWN_CARD, "name-unknown-card"),
    (NAME_PLAYER_EFFECTS, "name-player-effects"),
];

/// A card's or token's name (in English) in this thread's language: the
/// pack's, or for one of the engine's own names (`ENGINE_NAMES`), its
/// message, or for a token named by its subtypes (rule 111.4: "Goblin
/// Soldier Token"), those subtypes in the language and its word for "Token".
pub fn card_name(english: &str) -> String {
    if wordless() {
        return String::new();
    }
    if let Some((_, key)) = ENGINE_NAMES.iter().find(|(name, _)| *name == english) {
        return message(key, &[]);
    }
    if let Some(types) = english.strip_suffix(" Token").and_then(subtype_words) {
        return message("name-token", &[("types", Arg::Text(types))]);
    }
    with_catalog(|catalog| {
        let name = catalog
            .and_then(|c| c.cards.names.get(english))
            .cloned()
            .unwrap_or_else(|| english.to_string());
        marked(catalog.is_some_and(|c| c.pseudo), name)
    })
}

/// What a token is called before the word "token" ("a Goblin Soldier token",
/// "a Mowu token"): its name, or its subtypes if that's all its name says
/// (rule 111.4).
pub(crate) fn token_kind(token: &crate::card::CardDefinition) -> Arg {
    match token.name.strip_suffix(" Token") {
        Some(types) if types == token.subtypes.join(" ") => Arg::subtype(types),
        _ => Arg::name(token.name.clone()),
    }
}

/// Subtypes written as one phrase ("Goblin Soldier"), each in this thread's
/// language, joined as Japanese type lines join them; `None` when the
/// language lacks one of them, or in English.
fn subtype_words(english: &str) -> Option<String> {
    with_catalog(|catalog| {
        let catalog = catalog?;
        let words: Vec<&str> = english.split(' ').collect();
        let mut out: Vec<&str> = vec![];
        let mut at = 0;
        while at < words.len() {
            // A subtype can be two words ("Time Lord", rule 205.3m).
            let (n, word) = [2, 1].into_iter().find_map(|n| {
                let phrase = words.get(at..at + n)?.join(" ");
                Some((n, catalog.cards.subtypes.get(&phrase)?.as_str()))
            })?;
            out.push(word);
            at += n;
        }
        Some(out.join("・"))
    })
}

/// A player's name in this thread's language: a name someone gave the
/// player is shown as it is; the engine's default names ("Player 1",
/// `GameConfig::two_player`, `Scenario`) in the language's words.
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

/// A piece of a card's rules text (in English: an ability's text, a
/// keyword line, a mode) in this thread's language: the paragraph's
/// translation, or each line's when it spans several; English when the
/// pack lacks any of it.
pub fn card_text(english: &str) -> String {
    if wordless() {
        return String::new();
    }
    with_catalog(|catalog| {
        let text = catalog
            .and_then(|c| translate_text(&c.cards.text, english))
            .unwrap_or_else(|| english.to_string());
        marked(catalog.is_some_and(|c| c.pseudo), text)
    })
}

fn translate_text(map: &HashMap<String, String>, english: &str) -> Option<String> {
    if let Some(t) = map.get(english) {
        return Some(t.clone());
    }
    if english.contains('\n') {
        let lines: Option<Vec<String>> = english.split('\n').map(|l| map.get(l).cloned()).collect();
        return lines.map(|l| l.join("\n"));
    }
    None
}

/// A subtype (in English, "Elf"), or several in a row ("Goblin Soldier"),
/// in this thread's language.
pub fn subtype(english: &str) -> String {
    if wordless() {
        return String::new();
    }
    if english.contains(' ')
        && let Some(words) = subtype_words(english)
    {
        return words;
    }
    with_catalog(|catalog| {
        let name = catalog
            .and_then(|c| c.cards.subtypes.get(english))
            .cloned()
            .unwrap_or_else(|| english.to_string());
        marked(catalog.is_some_and(|c| c.pseudo), name)
    })
}

/// A card's type line (in English, "Creature — Elf Druid") in this
/// thread's language: as a card printed it, else English.
pub fn type_line(english: &str) -> String {
    if wordless() {
        return String::new();
    }
    with_catalog(|catalog| {
        let line = catalog
            .and_then(|c| c.cards.type_lines.get(english))
            .cloned()
            .unwrap_or_else(|| english.to_string());
        marked(catalog.is_some_and(|c| c.pseudo), line)
    })
}

/// The cards' display data (the JSON `cards::export` writes as
/// `display.json`: `{"sets": .., "cards": {oracle id: ..}, "tokens":
/// {oracle id: ..}}`) with each card's, token's and face's name, type line
/// and text in this thread's language ([`card_name`], [`type_line`],
/// [`card_text`]), everything else as it is. A field joining several
/// faces ("Fire // Ice", texts joined by a "//" line) takes the language's
/// words for the whole when it has them, else each face's. In English the
/// data comes back as it is, and so does anything that isn't JSON.
pub fn localize_display(display_json: &str) -> String {
    use serde_json::Value;
    let unchanged = with_catalog(|c| c.is_none_or(|c| !c.pseudo && c.cards.is_empty()));
    if unchanged {
        return display_json.to_string();
    }
    let Ok(mut data) = serde_json::from_str::<Value>(display_json) else {
        return display_json.to_string();
    };
    /// `entry[field]` in this thread's language: through `one` for one
    /// face, or each part of it between `sep` when the language lacks the
    /// whole (`has`).
    fn localize(
        entry: &mut Value,
        field: &str,
        sep: &str,
        has: fn(&CardText, &str) -> bool,
        one: fn(&str) -> String,
    ) {
        let Some(english) = entry.get(field).and_then(Value::as_str) else {
            return;
        };
        if english.is_empty() {
            return;
        }
        let whole = with_catalog(|c| c.is_some_and(|c| has(&c.cards, english)));
        let words = if whole || !english.contains(sep) {
            one(english)
        } else {
            english.split(sep).map(one).collect::<Vec<_>>().join(sep)
        };
        entry[field] = Value::String(words);
    }
    fn localize_entry(entry: &mut Value) {
        localize(
            entry,
            "name",
            " // ",
            |c, s| c.names.contains_key(s),
            card_name,
        );
        localize(
            entry,
            "type_line",
            " // ",
            |c, s| c.type_lines.contains_key(s),
            type_line,
        );
        localize(
            entry,
            "text",
            "\n//\n",
            |c, s| translate_text(&c.text, s).is_some(),
            card_text,
        );
    }
    for group in ["cards", "tokens"] {
        let Some(entries) = data.get_mut(group).and_then(Value::as_object_mut) else {
            continue;
        };
        for (oracle, entry) in entries.iter_mut() {
            localize_entry(entry);
            // The image of a printing in the language, when it has one.
            if let Some(image) =
                with_catalog(|c| c.and_then(|c| c.cards.images.get(oracle).cloned()))
            {
                entry["scryfall"] = Value::String(image);
            }
            if let Some(faces) = entry.get_mut("faces").and_then(Value::as_array_mut) {
                faces.iter_mut().for_each(localize_entry);
            }
        }
    }
    serde_json::to_string(&data).unwrap_or_else(|_| display_json.to_string())
}

impl CardText {
    /// Whether it has no words at all.
    fn is_empty(&self) -> bool {
        self.names.is_empty()
            && self.text.is_empty()
            && self.subtypes.is_empty()
            && self.type_lines.is_empty()
            && self.images.is_empty()
    }
}

/// Message `key` of `bundle` formatted with `args`, or `None` when the
/// bundle lacks it or it doesn't format cleanly (a value it names isn't
/// given).
fn format(bundle: &FluentBundle<FluentResource>, key: &str, args: &FluentArgs) -> Option<String> {
    let pattern = bundle.get_message(key)?.value()?;
    let mut errors = vec![];
    let text = bundle.format_pattern(pattern, Some(args), &mut errors);
    errors.is_empty().then(|| text.into_owned())
}

/// A message in this thread's language, now: `tr!("key")`, or with values,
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

struct English {
    bundle: FluentBundle<FluentResource>,
    keys: Vec<String>,
}

fn english() -> &'static English {
    static ENGLISH_CATALOG: OnceLock<English> = OnceLock::new();
    ENGLISH_CATALOG.get_or_init(|| {
        let (bundle, keys) = bundle("en".parse().expect("a language tag"), ENGLISH)
            .unwrap_or_else(|e| panic!("the English catalog: {}", e.join("; ")));
        English { bundle, keys }
    })
}

/// A Fluent bundle of `ftl` for `id`, and the ids of its messages.
fn bundle(
    id: unic_langid::LanguageIdentifier,
    ftl: &str,
) -> Result<(FluentBundle<FluentResource>, Vec<String>), Vec<String>> {
    let resource = FluentResource::try_new(ftl.to_string())
        .map_err(|(_, errors)| errors.iter().map(|e| format!("{e:?}")).collect::<Vec<_>>())?;
    let keys = resource
        .entries()
        .filter_map(|e| match e {
            fluent_syntax::ast::Entry::Message(m) => Some(m.id.name.to_string()),
            _ => None,
        })
        .collect();
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // The words exactly as written: no Unicode isolation marks around
    // values.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .map_err(|errors| errors.iter().map(|e| format!("{e:?}")).collect::<Vec<_>>())?;
    Ok((bundle, keys))
}
