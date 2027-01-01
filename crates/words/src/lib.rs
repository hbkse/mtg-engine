//! What reads as words and what doesn't, of the text the engine hands a
//! client: checks that the test suites and the solver's `fuzz` example
//! share.

use mtg_engine_core as mtg_engine;
use mtg_engine_core::{GameState, InvalidAction};

/// Why `text`, a string the engine hands a client (a decision's
/// description, a label, a log line, an error message), looks like Rust
/// `Debug` output or is otherwise unreadable, or `None` when it reads as
/// words: no `{ `, `::`, `Some(`, `PlayerId(`, `ObjectId(`, no CamelCase or
/// snake_case identifier, no empty or space-led text, and no stand-in for
/// words the engine doesn't have (`effect-other`).
pub fn unreadable(text: &str) -> Option<String> {
    for marker in [
        "{ ",
        " }",
        "::",
        "Some(",
        "None",
        "PlayerId(",
        "ObjectId(",
        "[]",
        "\\\"",
    ] {
        if text.contains(marker) {
            return Some(format!("contains {marker:?}"));
        }
    }
    if text.trim().is_empty() {
        return Some("is empty".into());
    }
    if text.to_lowercase().contains("what the card says") {
        return Some("says nothing of what happens".into());
    }
    if text.starts_with(' ') || text.contains("  ") || text.contains(" ,") {
        return Some("has a missing word".into());
    }
    for word in text.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
        if word.contains('_') && word.chars().any(|c| c.is_alphabetic()) {
            return Some(format!("has the identifier {word:?}"));
        }
        let chars: Vec<char> = word.chars().collect();
        // "PrecombatMain", "DeclareAttackers": a lowercase letter followed
        // by an uppercase one inside a word, unless a card's name has the
        // word ("SeeD", "PuPu") or it's a flavor word (207.2d).
        if chars
            .windows(2)
            .any(|w| w[0].is_lowercase() && w[1].is_uppercase())
            && !card_name_words().contains(word)
            && !FLAVOR_WORDS.contains(&word)
        {
            return Some(format!("has the identifier {word:?}"));
        }
    }
    None
}

/// Why `text`, rendered within `i18n::marking_words` (every message wrapped
/// in `⟦…⟧`), isn't one whole message from the catalog, or `None` when it is: it must open with
/// a message and close with the same one. Words outside any message were
/// written outside the catalog; two messages side by side were put
/// together outside it.
pub fn not_from_catalog(text: &str) -> Option<String> {
    if !text.starts_with('⟦') {
        return Some("starts outside a message".into());
    }
    let mut depth = 0;
    for (at, c) in text.char_indices() {
        match c {
            '⟦' => depth += 1,
            '⟧' => {
                depth -= 1;
                if depth == 0 && at + c.len_utf8() < text.len() {
                    return Some("has words after its message ends".into());
                }
            }
            _ => {}
        }
    }
    (depth != 0).then(|| "has an unclosed message".into())
}

/// Panics unless the refusal `e` (`what` says where it came from) shows,
/// within `i18n::marking_words`, as one whole message of the catalog, its
/// reason (if it has one) too: a message of its own, never plain text.
pub fn assert_refusal_from_catalog(what: &str, e: &InvalidAction) {
    let shown = mtg_engine::i18n::marking_words(|| e.to_string());
    if let Some(why) = not_from_catalog(&shown) {
        panic!("{what}: refusal {shown:?} {why}");
    }
    let reason = match e {
        InvalidAction::CannotPayCost { reason }
        | InvalidAction::IllegalAttacker { reason, .. }
        | InvalidAction::IllegalBlocker { reason, .. }
        | InvalidAction::InvalidChoice { reason }
        | InvalidAction::InvalidReplacementOrder { reason, .. } => reason,
        _ => return,
    };
    assert_ne!(
        reason.key, "verbatim",
        "{what}: refusal {shown:?} has a plain-text reason"
    );
    let reason = mtg_engine::i18n::marking_words(|| reason.render());
    if let Some(why) = not_from_catalog(&reason) {
        panic!("{what}: refusal reason {reason:?} {why}");
    }
}

/// Flavor words (rule 207.2d) written like an identifier.
const FLAVOR_WORDS: &[&str] = &["RadAway"];

/// Every word of an implemented card's name.
fn card_name_words() -> &'static std::collections::HashSet<String> {
    static WORDS: std::sync::OnceLock<std::collections::HashSet<String>> =
        std::sync::OnceLock::new();
    WORDS.get_or_init(|| {
        mtg_engine::registry::implemented()
            .iter()
            .flat_map(|(_, name)| {
                name.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect()
    })
}

/// Panics if `text` (`what` says where it came from) is unreadable.
pub fn assert_readable(what: &str, text: &str) {
    if let Some(why) = unreadable(text) {
        panic!("{what}: {text:?} {why}");
    }
}

/// Every string a serialized client-facing value (a decision, a query's
/// answer) carries as text to show — the fields named `description`,
/// `detail`, `label`, `labels`, `prompt`, `text`, `reason`, `message`,
/// `keyword_names`, `face_down`, `chosen`, `mode_labels`, `step_name`,
/// `phase_name` and the other label fields the queries add, at any depth
/// — checked with `assert_readable`. Other strings are data (enum tags,
/// names, subtypes) a client reads, not shows.
pub fn assert_json_readable(what: &str, value: &serde_json::Value) {
    fn strings(what: &str, value: &serde_json::Value) {
        match value {
            serde_json::Value::String(text) => assert_readable(what, text),
            serde_json::Value::Array(items) => items.iter().for_each(|i| strings(what, i)),
            _ => {}
        }
    }
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                assert_json_readable(what, item);
            }
        }
        serde_json::Value::Object(fields) => {
            for (key, item) in fields {
                // `chosen` is text as `PermanentView`'s list of choices in
                // words; a single tag under that name is data (a pile
                // choice's `CardDestination`, "FaceUp").
                let data_tag = key == "chosen" && item.is_string();
                if CLIENT_TEXT_FIELDS.contains(&key.as_str()) && !data_tag {
                    strings(&format!("{what} ({key})"), item);
                }
                assert_json_readable(what, item);
            }
        }
        _ => {}
    }
}

/// Panics unless every log entry of `s`, and every word of its
/// replacement-order choices, is one whole message from the catalog
/// (`not_from_catalog`).
pub fn assert_log_from_catalog(what: &str, s: &GameState) {
    let (log, choices) = mtg_engine::i18n::marking_words(|| {
        (
            mtg_engine::queries::log_text(s),
            mtg_engine::queries::replacement_choice_text(s),
        )
    });
    let choice_words = choices
        .into_iter()
        .flat_map(|c| std::iter::once(c.event).chain(c.effects));
    for line in log.into_iter().chain(choice_words) {
        if let Some(why) = not_from_catalog(&line) {
            panic!("{what}: log {line:?} {why}");
        }
    }
}

/// The client-facing text of a state: its log and its pending decision
/// (the decision's descriptions and `queries::choice_labels`), what asks it,
/// the stack and the effects shown by the players, checked with
/// `assert_readable`.
pub fn assert_state_readable(what: &str, s: &GameState) {
    for line in mtg_engine::queries::log_text(s) {
        assert_readable(&format!("{what}: log"), &line);
    }
    if let Some(d) = &s.pending {
        let json = serde_json::to_value(d).expect("a decision serializes");
        assert_json_readable(&format!("{what}: pending decision"), &json);
    }
    assert_prompt_readable(what, s);
    for item in mtg_engine::queries::stack_view(s, None) {
        assert_item_readable(&format!("{what}: stack"), &item);
    }
    let asker = mtg_engine::queries::request(s).and_then(|r| r.asker);
    if let Some(asker) = &asker {
        assert_item_readable(&format!("{what}: asker"), asker);
    }
    // What a spell or ability asks is shown with it.
    use mtg_engine::Decision as D;
    let asks = matches!(
        s.pending,
        Some(
            D::TriggerTargets { spell: None, .. } | D::TriggerMode { .. } | D::EffectChoice { .. }
        )
    );
    assert!(
        asker.is_some() || !asks,
        "{what}: nothing asks {:?}",
        s.pending
    );
    for effect in mtg_engine::queries::effects_view(s, None) {
        let what = format!("{what}: effect {:?}", effect.label);
        let words = [effect.when, effect.duration, effect.source_name];
        for text in words.into_iter().flatten().chain([effect.label]) {
            assert_readable(&what, &text);
        }
        // Some do nothing by themselves (energy) and have no text.
        if !effect.text.is_empty() {
            assert_readable(&what, &effect.text);
        }
    }
}

/// A spell's or ability's words on the stack: an ability says what it does.
fn assert_item_readable(what: &str, item: &mtg_engine::queries::StackItemView) {
    let what = format!("{what} {:?}", item.label);
    assert_readable(&what, &item.label);
    if item.kind != mtg_engine::queries::StackItemKind::Spell {
        assert!(item.text.is_some(), "{what}: an ability without text");
    }
    for text in item.text.iter().chain(&item.source_name) {
        assert_readable(&what, text);
    }
    for target in &item.targets {
        assert_readable(&what, &target.label);
    }
}

/// The pending decision has its description in words
/// (`queries::pending_description`, none without a decision), and each
/// of its option labels (`queries::choice_labels`) reads as words. Each is
/// one whole message (`assert_prompt_from_catalog`).
pub fn assert_prompt_readable(what: &str, s: &GameState) {
    let Some(_) = &s.pending else {
        assert_eq!(mtg_engine::queries::pending_description(s), None, "{what}");
        return;
    };
    let description = mtg_engine::queries::pending_description(s)
        .unwrap_or_else(|| panic!("{what}: a pending decision without a description"));
    let json = serde_json::to_value(&description).expect("a description serializes");
    assert_json_readable(&format!("{what}: decision description"), &json);
    for label in mtg_engine::queries::choice_labels(s) {
        // One without words is of something the decision lists itself.
        if !label.is_empty() {
            assert_readable(&format!("{what}: choice label"), &label);
        }
    }
    assert_every_option_shown(what, s);
    assert_prompt_from_catalog(what, s);
}

/// Panics unless every option the pending decision offers has words or
/// something to show for it.
pub fn assert_every_option_shown(what: &str, s: &GameState) {
    use mtg_engine::queries::Asked;
    let Some(Asked::Option {
        options,
        labels,
        shows,
    }) = mtg_engine::queries::request(s).map(|r| r.asked)
    else {
        return;
    };
    for o in options {
        assert!(
            shows.get(o).is_some() || labels.get(o).is_some_and(|l| !l.is_empty()),
            "{what}: option {o} has no words: {:?}",
            s.pending
        );
    }
}

/// Panics unless the pending decision's description (for the
/// player deciding and for the other player's view) and its option labels
/// are each one whole message from the catalog (`not_from_catalog`).
pub fn assert_prompt_from_catalog(what: &str, s: &GameState) {
    let Some(decision) = &s.pending else {
        return;
    };
    let other = s
        .players
        .iter()
        .map(|p| p.id)
        .find(|p| *p != decision.player());
    let check = |at: &str, text: &str| {
        if let Some(why) = not_from_catalog(text) {
            panic!("{what}: {at} {text:?} {why} (decision {decision:?})");
        }
    };
    mtg_engine::i18n::marking_words(|| {
        for viewer in [None, other] {
            let d = mtg_engine::queries::pending_description_for(s, viewer)
                .unwrap_or_else(|| panic!("{what}: a pending decision without a description"));
            check("decision text", &d.text);
            if let Some(source) = &d.source {
                check("decision source", source);
            }
            if let Some(detail) = &d.detail {
                check("decision detail", detail);
            }
        }
        // An option without words has a blank label.
        for label in mtg_engine::queries::choice_labels(s) {
            if !label.is_empty() {
                check("choice label", &label);
            }
        }
    });
}

/// The fields of a client-facing value that hold text to show
/// (`assert_json_readable`).
pub const CLIENT_TEXT_FIELDS: &[&str] = &[
    "description",
    "detail",
    "keyword_names",
    "face_down",
    "chosen",
    "mode_labels",
    "step_name",
    "phase_name",
    "step_label",
    "added_name",
    "marks",
    "extra_turns_label",
    "done_label",
    "skip_label",
    "counter_labels",
    "none_label",
    "limit_label",
    "warning",
    "cost_label",
    "modes_prompt",
    "alternative_label",
    "mana_prompt",
    "protector_label",
    "attacks",
    "faces",
    "front",
    "back",
    "halves",
    "adventure",
    "modes",
    "modes_with_teamwork",
    "teamwork",
    "x",
    "kickers",
    "life_or_pay",
    "offspring",
    "gift",
    "optional_cost",
    "flash_surcharge",
    "own_flash",
    "flashback",
    "plotted",
    "phyrexian",
    "foretell",
    "foretell_detail",
    "plots",
    "plot_detail",
    "suspend",
    "suspend_detail",
    "label",
    "labels",
    "prompt",
    "text",
    "reason",
    "message",
];

/// Fields of `CastInfo` named like text fields that hold data (mana
/// costs: "{1}{R}", a kicker's cost), not words to show.
const CAST_INFO_DATA: &[&str] = &[
    "kickers",
    "offspring",
    "flashback",
    "foretell",
    "plots",
    "suspend",
    "life_or_pay",
    "flash_surcharge",
];

/// Every string of a client-facing value's text fields (as
/// `assert_json_readable` finds them), rendered within `i18n::marking_words`,
/// is one whole message or piece of card text (`not_from_catalog`): each
/// failure, with `what` and where.
pub fn json_not_from_catalog(what: &str, value: &serde_json::Value) -> Vec<String> {
    fn strings(what: &str, value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::String(text) => {
                if let Some(why) = not_from_catalog(text) {
                    out.push(format!("{what}: {text:?} {why}"));
                }
            }
            serde_json::Value::Array(items) => items.iter().for_each(|i| strings(what, i, out)),
            _ => {}
        }
    }
    fn walk(what: &str, value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Array(items) => items.iter().for_each(|i| walk(what, i, out)),
            serde_json::Value::Object(fields) => {
                let cast_info = fields.contains_key("labels") && fields.contains_key("has_x");
                for (key, item) in fields {
                    let data_tag = key == "chosen" && item.is_string();
                    let data = cast_info && CAST_INFO_DATA.contains(&key.as_str());
                    if CLIENT_TEXT_FIELDS.contains(&key.as_str()) && !data_tag && !data {
                        strings(&format!("{what} ({key})"), item, out);
                    }
                    walk(what, item, out);
                }
            }
            _ => {}
        }
    }
    let mut out = vec![];
    walk(what, value, &mut out);
    out
}
