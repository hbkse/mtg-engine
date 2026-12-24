//! Localization (`mtg_engine::i18n`): every word a client shows comes from
//! the message catalog, so a translation replaces all of them. The English
//! catalog (`crates/core/src/i18n/en/`) has every message the engine
//! asks for and no other; under the pseudo-language each string a query
//! gives is one whole message (`common::unlocalized`); a loaded language
//! translates what it has and leaves the rest in English.
//!
//! Every query, the pending decision's words, the log, refusals and the
//! cards' display data are in the catalog; the every-card sweeps
//! (`smoke_all_cards`, `queries_agreement`) check them under the
//! pseudo-language too, and the language packs in `languages/` are checked
//! against English here.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::i18n::{self, Language};
use mtg_engine::queries;
use mtg_engine::turn::ExtraTurn;
use mtg_engine::*;
use std::collections::BTreeSet;

use std::path::Path;

/// The message ids `en.ftl` defines.
fn english_keys() -> BTreeSet<String> {
    i18n::ENGLISH
        .lines()
        .filter(|l| l.starts_with(|c: char| c.is_ascii_lowercase()))
        .filter_map(|l| l.split_once(" =").map(|(k, _)| k.to_string()))
        .collect()
}

/// The engine's source (`crates/core/src`), file by file.
fn core_sources() -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    let mut out = vec![];
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/core/src"),
        &mut out,
    );
    out
}

/// The ids the engine's source asks for by name: the first argument of
/// every `tr!`, `msg!`, `Message::new`, `message` and `try_message` call
/// that is a literal.
fn keys_asked_for(sources: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for text in sources {
        let calls = ["tr!(", "msg!(", "Message::new(", "message(", "try_message("];
        for (at, call) in calls.iter().flat_map(|c| text.match_indices(c)) {
            let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
            let before = &text[line_start..at];
            // `include_str!(`, `fn message(`, and calls named in comments.
            if before.ends_with(|c: char| c.is_alphanumeric() || c == '_')
                || before.contains("//")
                || before.trim_end().ends_with("fn")
            {
                continue;
            }
            let rest = text[at + call.len()..].trim_start();
            let Some(rest) = rest.strip_prefix('"') else {
                continue;
            };
            let end = rest.find('"').expect("a closing quote");
            out.insert(rest[..end].to_string());
        }
    }
    out
}

/// The counter messages the engine asks for by a literal id.
const COUNTER_KINDS_BUILT_IN: &[&str] =
    &["counter-plus-one", "counter-minus-one", "counter-loyalty"];

/// The English catalog parses, has every message the engine asks for, and
/// none it doesn't: each is asked for by name, or its id is written in the
/// source to be asked for later, or (a named counter's) made from data.
#[test]
fn the_english_catalog_has_exactly_the_messages_the_engine_uses() {
    let english = Language::load("en", i18n::ENGLISH).expect("the catalog parses");
    assert!(english.missing_keys().is_empty());
    let defined = english_keys();
    let sources = core_sources();
    let asked = keys_asked_for(&sources);
    let missing: Vec<_> = asked.difference(&defined).collect();
    assert!(
        missing.is_empty(),
        "asked for but not in the catalog: {missing:?}"
    );
    let unused: Vec<_> = defined
        .iter()
        .filter(|k| {
            let literal = format!("\"{k}\"");
            !sources.iter().any(|s| s.contains(&literal))
        })
        .filter(|k| !k.starts_with("counter-") || COUNTER_KINDS_BUILT_IN.contains(&k.as_str()))
        .collect();
    assert!(
        unused.is_empty(),
        "in the catalog but never asked for: {unused:?}"
    );
}

/// Positions whose turn view uses every word it has: added combat phases,
/// extra turns (several, for "then 1 more"), an added lone step, a
/// first-strike step.
fn turn_positions() -> Vec<GameState> {
    let mut out = vec![];
    for step in [
        Step::Upkeep,
        Step::PrecombatMain,
        Step::DeclareBlockers,
        Step::End,
    ] {
        out.push(Scenario::new().step(step).build());
    }
    let mut s = Scenario::new().step(Step::PrecombatMain).build();
    s.turn.extra_combat_phases = 2;
    for player in [P0, P1] {
        s.turn.extra_turns.push(ExtraTurn {
            player,
            rules: vec![],
            id: 0,
        });
    }
    out.push(s.clone());
    s.turn.extra_turns.truncate(1);
    out.push(s);
    // Rule 500.11: an upkeep step added after this phase, as its own phase.
    let mut s = Scenario::new().step(Step::PrecombatMain).build();
    s.turn.phases_after = vec![Step::BeginningOfCombat, Step::Upkeep];
    out.push(s);
    let mut s = Scenario::new().step(Step::Upkeep).build();
    s.turn.lone_step_phase = true;
    out.push(s);
    out
}

/// Every string in `value` but the enum tags of a turn view (a step, a
/// phase kind, when a phase is), with where it is.
fn turn_view_words(value: &serde_json::Value, at: &str, out: &mut Vec<(String, String)>) {
    match value {
        serde_json::Value::String(s) => out.push((at.to_string(), s.clone())),
        serde_json::Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                turn_view_words(item, &format!("{at}[{i}]"), out);
            }
        }
        serde_json::Value::Object(fields) => {
            for (key, item) in fields {
                if !matches!(key.as_str(), "step" | "first" | "kind" | "when") {
                    turn_view_words(item, &format!("{at}.{key}"), out);
                }
            }
        }
        _ => {}
    }
}

/// Every word of the turn view, for each viewer, is one whole message
/// from the catalog.
#[test]
fn the_turn_view_words_all_come_from_the_catalog() {
    let pseudo = Language::pseudo();
    for (i, s) in turn_positions().iter().enumerate() {
        for viewer in [None, Some(P0), Some(P1)] {
            let view = i18n::with_language(&pseudo, || queries::turn_view_for(s, viewer));
            let json = serde_json::to_value(&view).unwrap();
            let mut words = vec![];
            turn_view_words(&json, "turn_view", &mut words);
            assert!(!words.is_empty());
            for (at, text) in words {
                if let Some(why) = unlocalized(&text) {
                    panic!("position {i}, viewer {viewer:?}: {at} = {text:?} {why}");
                }
            }
        }
    }
}

/// A loaded language gives its words, with its plural forms, and English
/// for the messages it lacks; outside `with_language` the words are
/// English again.
#[test]
fn a_loaded_language_translates_and_falls_back_to_english() {
    let german = Language::load(
        "de",
        "step-label-upkeep = Versorgung\n\
         phase-label-main = Hauptphase { $number }\n\
         turn-mark-combats = { $count ->\n    [one] +1 Kampf\n   *[other] +{ $count } Kämpfe\n}\n",
    )
    .expect("the catalog parses");
    assert_eq!(german.tag(), "de");
    assert!(german.unknown_keys().is_empty());
    assert!(
        german
            .missing_keys()
            .contains(&"step-label-draw".to_string())
    );

    let s = Scenario::new().step(Step::Upkeep).build();
    let view = i18n::with_language(&german, || queries::turn_view(&s));
    assert_eq!(view.step_label, "Versorgung");
    let labels: Vec<&str> = view.phases.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(
        labels,
        ["Beginning", "Hauptphase 1", "Combat", "Hauptphase 2", "End"]
    );
    let steps: Vec<&str> = view.phases[0]
        .steps
        .iter()
        .map(|s| s.label.as_str())
        .collect();
    assert_eq!(steps, ["Untap", "Versorgung", "Draw"]);

    let mut s = Scenario::new().step(Step::PrecombatMain).build();
    for (combats, mark) in [(1, "+1 Kampf"), (2, "+2 Kämpfe")] {
        s.turn.extra_combat_phases = combats;
        let view = i18n::with_language(&german, || queries::turn_view(&s));
        assert_eq!(view.marks, [mark]);
    }

    assert_eq!(queries::turn_view(&s).marks, ["+2 combat"]);
    assert_eq!(i18n::current().tag(), "en");
}

/// A catalog that doesn't parse, or a tag that isn't a language, is
/// refused with what's wrong; a message English doesn't have is reported.
#[test]
fn a_bad_catalog_is_refused() {
    assert!(Language::load("de", "step-label-upkeep = {").is_err());
    assert!(Language::load("not a tag", "").is_err());
    let typo = Language::load("de", "step-lable-upkeep = Versorgung\n").unwrap();
    assert_eq!(typo.unknown_keys(), ["step-lable-upkeep"]);
}

/// Every named counter kind a card or token puts or names has its message
/// (`counter-<name>`), and every such message is a kind some card uses.
#[test]
fn every_named_counter_has_a_message() {
    fn named(value: &serde_json::Value, out: &mut BTreeSet<String>) {
        match value {
            serde_json::Value::Object(fields) => {
                for (k, v) in fields {
                    if k == "Named"
                        && let Some(name) = v.as_str()
                    {
                        out.insert(name.to_string());
                    }
                    named(v, out);
                }
            }
            serde_json::Value::Array(items) => items.iter().for_each(|i| named(i, out)),
            _ => {}
        }
    }
    let mut kinds = BTreeSet::new();
    for (id, _) in mtg_engine::cards::implemented() {
        let card = mtg_engine::cards::card(&id).unwrap();
        named(&crate::common::definition_json(&card), &mut kinds);
    }
    for token in mtg_engine::cards::tokens::all() {
        named(&crate::common::definition_json(&token), &mut kinds);
    }
    // The kinds the rules name themselves (rules 122.1f, 122.1h, 310.4,
    // 728.1), and hexproof's variants (rules 122.1b, 702.11d), which a card
    // gives by copying an object's keywords, never by name.
    for k in ["poison", "finality", "defense", "rad"] {
        kinds.insert(k.to_string());
    }
    for k in [
        "white",
        "blue",
        "black",
        "red",
        "green",
        "monocolored",
        "multicolored",
        "artifacts",
        "battles",
        "creatures",
        "enchantments",
        "instants",
        "lands",
        "planeswalkers",
        "sorceries",
    ] {
        kinds.insert(format!("hexproof from {k}"));
    }
    // A kind without its message trips a debug assertion as it's named.
    for kind in &kinds {
        let words = queries::describe::counter_name(&CounterKind::Named(kind.clone()));
        assert!(!words.is_empty(), "{kind:?}");
    }
    let named_messages = english_keys()
        .into_iter()
        .filter(|k| k.starts_with("counter-") && !COUNTER_KINDS_BUILT_IN.contains(&k.as_str()))
        .count();
    assert_eq!(
        named_messages,
        kinds.len(),
        "a counter message no card uses, or two kinds sharing one: {kinds:?}"
    );
}

/// A language's catalog in the repository: its topic files
/// (`languages/<tag>/*.ftl`) in one text.
fn repo_catalog(tag: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("languages")
        .join(tag);
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "ftl"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap() + "\n")
        .collect()
}

/// The Japanese catalog parses, translates every English message and only
/// those, and each of its messages uses only values the English one is
/// given.
#[test]
fn the_japanese_catalog_fits_the_english_one() {
    let ftl = repo_catalog("ja");
    let japanese = Language::load("ja", &ftl).expect("the Japanese catalog parses");
    assert!(
        japanese.unknown_keys().is_empty(),
        "not in English: {:?}",
        japanese.unknown_keys()
    );
    // Japanese is complete: no English message is shown in English.
    assert!(
        japanese.missing_keys().is_empty(),
        "not translated: {:?}",
        japanese.missing_keys()
    );
    let english = i18n::message_variables(i18n::ENGLISH);
    for (key, vars) in i18n::message_variables(&ftl) {
        let given = &english[&key];
        let extra: Vec<_> = vars.difference(given).collect();
        assert!(
            extra.is_empty(),
            "{key} uses {extra:?}, which English doesn't give"
        );
    }
}

/// The build's Japanese pack, with a few cards' words: a checkout has the
/// cards' printed words only once `scripts/fetch_language.py` got them.
fn japanese() -> Language {
    let elves = LLANOWAR_ELVES;
    let cards = serde_json::json!({
        "names": { "Llanowar Elves": "ラノワールのエルフ", "Lightning Bolt": "稲妻" },
        "text": { "Flying": "飛行" },
        "subtypes": {
            "Elf": "エルフ", "Goblin": "ゴブリン", "Soldier": "兵士", "Treasure": "宝物"
        },
        "images": { elves.as_str(): "00000000-0000-0000-0000-000000000000" },
    });
    mtg_engine::cards::language("ja")
        .expect("this build has Japanese")
        .expect("the Japanese pack loads")
        .with_cards(&cards.to_string())
        .unwrap()
}

/// The Japanese pack loads from the build (`cards::language`), and gives
/// the engine's words and the cards' words in Japanese: a step's label, a
/// card's name, a keyword line, a subtype.
#[test]
fn the_japanese_pack_speaks_japanese() {
    assert!(mtg_engine::cards::languages().contains(&"ja"));
    let japanese = japanese();
    assert_eq!(japanese.tag(), "ja");
    let s = Scenario::new().step(Step::Upkeep).build();
    let view = i18n::with_language(&japanese, || queries::turn_view(&s));
    assert_eq!(view.step_label, "アップキープ");
    i18n::with_language(&japanese, || {
        assert_eq!(i18n::card_name("Llanowar Elves"), "ラノワールのエルフ");
        assert_eq!(i18n::card_text("Flying"), "飛行");
        assert_eq!(i18n::subtype("Elf"), "エルフ");
    });
    assert!(mtg_engine::cards::language("xx").is_none());
}

/// The game log of a few turns of play (casting, a spell resolving,
/// damage, a creature dying, combat, turns and steps) is all whole
/// messages from the catalog, and reads as it should in English.
#[test]
fn the_game_log_words_all_come_from_the_catalog() {
    use mtg_engine::cards::ids::*;
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Each `apply` logs only what it did: the game's log is each call's
    // entries in turn, as a client keeps it.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    );
    let mut log = s.log.clone();
    let s = advance_until_logging(&s, &mut log, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[angel, bear], P1);
    log.extend(s.log.iter().cloned());
    let mut s = advance_until_logging(&s, &mut log, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    s.log = log;
    let english = queries::log_text(&s);
    for line in [
        "Player 1 casts Lightning Bolt",
        "Lightning Bolt deals 3 damage to Bear Cub",
        "Lightning Bolt resolves",
        "Player 1 attacks with Serra Angel and Bear Cub",
        "Serra Angel deals 4 damage to Player 2",
        "Player 2 declares no blockers",
        "(Player 2): upkeep step",
    ] {
        assert!(
            english.iter().any(|l| l.contains(line)),
            "{line:?} not in {english:#?}"
        );
    }
    assert_log_localized("a few turns", &s);
}

/// A face-down spell, a triggered ability with its text, and a choice of
/// the order of replacement effects are logged in whole messages, and the
/// choice's words (`queries::replacement_choice_text`) are too.
#[test]
fn the_log_names_and_replacement_choices_come_from_the_catalog() {
    use mtg_engine::cards::ids::*;
    // Rule 708.2: a face-down spell is named by the log's words for it.
    let s = Scenario::new()
        .hand(P0, &[AURELIAS_VINDICATOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand(P0, &AURELIAS_VINDICATOR).unwrap();
    let disguise = Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise).build(),
    ));
    let pseudo = Language::pseudo();
    let log = i18n::with_language(&pseudo, || queries::log_text(&s));
    assert!(
        log.iter().any(|l| l == "⟦⟦a face-down spell⟧ resolves⟧"),
        "{log:#?}"
    );
    assert_log_localized("face-down spell", &s);

    // A trigger with its text.
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    ));
    assert_log_localized("a trigger", &s);

    // Rule 616.1e: Twinflame Tyrant (older) and a prevention shield on
    // the Angel; the order is listed since the shield is used up.
    let shield = CardDefinition::instant(OracleId::new("test-shield"), "Shield", "{W}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Target(0))
            .next(Amount::Fixed(3))
            .effect(),
    );
    let s = Scenario::new()
        .battlefield(P0, &[TWINFLAME_TYRANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BURST_LIGHTNING])
        .card_in_hand(P0, shield)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let shield = s.find_in_hand_named(P0, "Shield").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shield,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let choices = queries::replacement_choice_text(&s);
    let [choice] = choices.as_slice() else {
        panic!("one choice expected: {choices:?}")
    };
    assert_eq!(choice.event, "2 damage from Burst Lightning to Serra Angel");
    assert_eq!(
        choice.effects,
        vec!["Twinflame Tyrant", "a prevention shield"]
    );
    assert_log_localized("a replacement choice", &s);
}

/// Positions with a pending decision of many kinds: a "you may", new
/// targets for a copy, "it becomes your choice of", a spell's mode chosen
/// by the opponent, an optional replacement with ways, pay life or enter
/// tapped, declaring attackers.
fn decision_positions() -> Vec<(&'static str, GameState)> {
    use mtg_engine::cards::ids::*;
    let mut out = vec![];
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    ));
    out.push(("you may", resolve_top(&s)));
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[SPINEROCK_TYRANT])
        .hand(P0, &[TWEEZE, ISLAND])
        .build();
    let s = cast(
        &s,
        P0,
        &TWEEZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    out.push(("copy it", s.clone()));
    out.push(("new targets", option(&s, P0, 1)));
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[PRIMAL_CLAY])
        .build();
    out.push((
        "becomes",
        resolve_top(&cast(&s, P0, &PRIMAL_CLAY, vec![], Payment::from_pool())),
    ));
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 5)
        .hand(P0, &[LIBRARY_OF_LAT_NAM])
        .build();
    let id = s.find_in_hand(P0, &LIBRARY_OF_LAT_NAM).unwrap();
    out.push((
        "opponent's mode",
        act(
            &s,
            GameAction::cast(P0, id)
                .payment(Payment::from_pool())
                .build(),
        ),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[JINNIE_FAY_JETMIRS_SECOND])
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(&s, P0, &RAISE_THE_ALARM, vec![], Payment::from_pool());
    out.push(("replacement ways", resolve_top(&s)));
    let s = Scenario::new().hand(P0, &[GODLESS_SHRINE]).build();
    out.push(("pay life", play_land(&s, P0, &GODLESS_SHRINE)));
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    out.push(("attackers", advance_until(&s, |s| s.pending.is_some())));
    out
}

/// The pending decision's words, for the player deciding and for the other
/// player, and its option labels are each one whole message from the
/// catalog, in every kind of decision.
#[test]
fn the_decision_words_all_come_from_the_catalog() {
    for (what, s) in decision_positions() {
        assert!(s.pending.is_some(), "{what}: a decision is pending");
        assert_prompt_localized(what, &s);
    }
}

/// A loaded language words the decisions: its messages, and English for
/// the ones it lacks.
#[test]
fn a_loaded_language_words_the_decisions() {
    let positions = decision_positions();
    let position = |name: &str| {
        positions
            .iter()
            .find(|(what, _)| *what == name)
            .map(|(_, s)| s.clone())
            .unwrap()
    };
    let german =
        Language::load("de", "decision-label-yes = Ja\ndecision-label-no = Nein\n").unwrap();
    let labels = i18n::with_language(&german, || queries::choice_labels(&position("you may")));
    assert_eq!(labels, ["Nein", "Ja"]);
    let german = Language::load(
        "de",
        "decision-copy-of = die Kopie von { $spell }\n\
         decision-new-targets-for = Wähle neue Ziele für { $what }\n",
    )
    .unwrap();
    let s = position("new targets");
    let d = i18n::with_language(&german, || queries::pending_description(&s)).unwrap();
    assert_eq!(d.text, "Wähle neue Ziele für die Kopie von Tweeze");
    assert_eq!(
        d.detail.as_deref(),
        Some("It targets your opponent; you may keep that target.")
    );
}

/// `action` refused in `s`, applied under the pseudo-language (so words
/// rendered as the refusal is made are marked too); the refusal and its
/// reason each show as one whole message (`common::assert_refusal_localized`).
fn pseudo_refusal(what: &str, s: &GameState, action: GameAction) -> InvalidAction {
    let e = i18n::with_language(&Language::pseudo(), || {
        apply(s, action, &ApplyFlags::NONE).expect_err(what)
    });
    assert_refusal_localized(what, &e);
    e
}

/// Why an action is refused comes whole from the catalog, reason and all:
/// casting without mana, an illegal target, a second land, a bad
/// replacement order, attacking with a tapped or summoning-sick creature,
/// blocking a flyer, a cost naming what it doesn't ask for.
#[test]
fn refusals_come_from_the_catalog() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .hand(P0, &[LIGHTNING_BOLT, FOREST, FOREST])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let e = pseudo_refusal(
        "no mana",
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .build(),
    );
    assert!(matches!(e, InvalidAction::CannotPayCost { .. }), "{e}");
    let e = pseudo_refusal(
        "a land as Lightning Bolt's target",
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Object(mountain)])
            .payment(Payment::tap(&[mountain]))
            .build(),
    );
    assert!(matches!(e, InvalidAction::IllegalTarget { .. }), "{e}");
    let e = pseudo_refusal(
        "a sacrifice the cost doesn't ask for",
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(mountain)],
                ..Payment::tap(&[mountain])
            })
            .build(),
    );
    assert!(matches!(e, InvalidAction::CannotPayCost { .. }), "{e}");
    let e = pseudo_refusal(
        "a replacement order for no choice",
        &s,
        GameAction::pass(P0).replacement_order(vec![ReplacementOrder {
            choice: 3,
            order: vec![0],
        }]),
    );
    assert!(
        matches!(e, InvalidAction::InvalidReplacementOrder { .. }),
        "{e}"
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s2 = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let forest = s2.find_in_hand(P0, &FOREST).unwrap();
    let e = pseudo_refusal(
        "a second land",
        &s2,
        GameAction::play_land(P0, forest).build(),
    );
    assert_eq!(e, InvalidAction::LandLimitReached);

    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield_tapped(P0, &[JUGGERNAUT])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let juggernaut = s.find_on_battlefield(P0, &JUGGERNAUT).unwrap();
    s.objects.get_mut(&bear).unwrap().summoning_sick = true;
    let attack = |id: ObjectId| {
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: id,
                target: AttackTarget::Player(P1),
            }],
        )
        .build()
    };
    for (what, id) in [("tapped", juggernaut), ("summoning sick", bear)] {
        let e = pseudo_refusal(what, &s, attack(id));
        assert!(matches!(e, InvalidAction::IllegalAttacker { .. }), "{e}");
    }
    assert_eq!(
        apply(&s, attack(bear), &ApplyFlags::NONE)
            .unwrap_err()
            .to_string(),
        format!("{bear} can't attack: summoning sickness")
    );

    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[BEAR_CUB]),
    );
    let angel_attacking = g.bf(P0, &SERRA_ANGEL);
    let blocker = g.bf(P1, &BEAR_CUB);
    g.attack(P0, &[angel_attacking], P1);
    g.advance_to(1, Step::DeclareBlockers);
    let e = pseudo_refusal(
        "a flyer blocked",
        &g.s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker,
                attacker: angel_attacking,
            }],
        )
        .build(),
    );
    assert!(matches!(e, InvalidAction::IllegalBlocker { .. }), "{e}");
    assert_eq!(
        e.to_string(),
        format!("{blocker} can't block: the attacker has flying")
    );
    let _ = angel;
}

/// Panics with every string of `value`'s text fields that isn't one whole
/// message under the pseudo-language (`common::json_unlocalized`).
fn assert_localized(what: &str, value: &impl serde::Serialize) {
    let json = serde_json::to_value(value).unwrap();
    let failures = json_unlocalized(what, &json);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The words of the cards a player can play and of their land plays, and
/// of attacking with enlist (rule 702.154a), all come from the catalog.
#[test]
fn the_play_and_attack_words_all_come_from_the_catalog() {
    use mtg_engine::cards::ids::*;
    let pseudo = Language::pseudo();
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[FOREST, ISLAND, LIGHTNING_BOLT])
        .build();
    let playable = i18n::with_language(&pseudo, || queries::playable_cards(&s, P0));
    assert_eq!(playable.cards.len(), 3, "the lands and the Bolt");
    assert_localized("playable_cards", &playable);
    // No land play left.
    let s = play_land(&s, P0, &FOREST);
    let playable = i18n::with_language(&pseudo, || queries::playable_cards(&s, P0));
    assert_eq!(playable.land_plays.remaining, Some(0));
    assert_localized("playable_cards", &playable);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COALITION_SKYKNIGHT, BEAR_CUB])
        .build();
    let attacks = i18n::with_language(&pseudo, || queries::attack_options(&s, P0));
    assert!(attacks.iter().any(|a| a.enlist_labels.is_some()));
    assert_localized("attack_options", &attacks);
}

/// The words of the special actions (rule 116.2): unlocking a Room's door
/// and turning a face-down permanent face up.
#[test]
fn the_special_action_words_all_come_from_the_catalog() {
    use mtg_engine::cards::ids::*;
    let pseudo = Language::pseudo();
    let s = Scenario::new()
        .battlefield(P0, &[ROARING_FURNACE_STEAMING_SAUNA])
        .unlocked(P0, &ROARING_FURNACE_STEAMING_SAUNA, &[SplitHalf::Left])
        .build();
    let doors = i18n::with_language(&pseudo, || queries::unlock_options(&s, P0));
    assert_eq!(doors.len(), 1, "the locked door");
    assert_localized("unlock_options", &doors);
    let (s, _) = crate::queries_common::face_down_craghorn(3);
    let ways = i18n::with_language(&pseudo, || queries::face_up_options(&s, P0));
    assert!(!ways.is_empty());
    assert_localized("face_up_options", &ways);
}

/// The words of a pending cast as an effect resolves (rule 608.2g) and of
/// casting a card for a keyword's alternative cost face down (rules 118.9,
/// 708.4).
#[test]
fn the_casting_words_all_come_from_the_catalog() {
    use crate::queries_common::*;
    use mtg_engine::cards::ids::*;
    let pseudo = Language::pseudo();
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[SPELLTWINE])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let twine = in_hand(&s, "Spelltwine");
    let targets = vec![
        Target::Object(s.player(P0).graveyard[0]),
        Target::Object(s.player(P1).graveyard[0]),
    ];
    let s = resolve_top(
        &auto_paid(&s, GameAction::cast(P0, twine).targets(targets).build()).expect("cast"),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice of copy, got {:?}", s.pending);
    };
    let s = choose(&s, P0, vec![candidates[0]]);
    let pending = i18n::with_language(&pseudo, || queries::pending_cast(&s)).unwrap();
    assert!(pending.description.is_some());
    assert_localized("pending_cast", &pending);
    let s = Scenario::new()
        .hand(P0, &[BATTERING_CRAGHORN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let craghorn = in_hand(&s, "Battering Craghorn");
    let info = i18n::with_language(&pseudo, || queries::cast_info(&s, craghorn, false)).unwrap();
    assert!(info.keyword_costs.iter().any(|k| k.face_down));
    assert_localized("cast_info", &info);
}

/// A loaded language gives the query labels in its words, and card names
/// in its card text's: "Lightning Bolt" cast in German.
#[test]
fn a_loaded_language_translates_the_query_labels() {
    use mtg_engine::cards::ids::*;
    let german = Language::load(
        "de",
        "play-cast = { $card } wirken\nplay-land = { $card } spielen\n",
    )
    .unwrap()
    .with_cards(r#"{"names": {"Lightning Bolt": "Blitzschlag", "Forest": "Wald"}}"#)
    .unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .build();
    let labels = |s: &GameState| -> BTreeSet<String> {
        queries::playable_cards(s, P0)
            .cards
            .into_iter()
            .map(|c| c.label)
            .collect()
    };
    let german_labels = i18n::with_language(&german, || labels(&s));
    assert_eq!(
        german_labels,
        BTreeSet::from(["Blitzschlag wirken".to_string(), "Wald spielen".to_string()])
    );
    assert_eq!(
        labels(&s),
        BTreeSet::from(["Cast Lightning Bolt".to_string(), "Play Forest".to_string()])
    );
}

/// Panics unless every string in `value` (a query's answer as JSON), but
/// the fields named in `data` (enum tags, oracle ids, the rules' own
/// subtype names), is one whole message from the catalog or a card's own
/// words, under the pseudo-language (`common::unlocalized`).
pub(crate) fn assert_json_localized(what: &str, value: &serde_json::Value, data: &[&str]) {
    fn walk(v: &serde_json::Value, at: &str, data: &[&str], out: &mut Vec<(String, String)>) {
        match v {
            serde_json::Value::String(s) => out.push((at.to_string(), s.clone())),
            serde_json::Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    walk(item, &format!("{at}[{i}]"), data, out);
                }
            }
            serde_json::Value::Object(fields) => {
                for (key, item) in fields {
                    if !data.contains(&key.as_str()) {
                        walk(item, &format!("{at}.{key}"), data, out);
                    }
                }
            }
            _ => {}
        }
    }
    let mut words = vec![];
    walk(value, what, data, &mut words);
    for (at, text) in words {
        if let Some(why) = unlocalized(&text) {
            panic!("{at} = {text:?} {why}");
        }
    }
}

/// The fields of a `PermanentView` that are data, not words.
pub(crate) const BOARD_DATA: &[&str] = &["types", "subtypes", "keywords", "melded"];

/// The fields of an `EffectView` that are data, not words.
pub(crate) const EFFECTS_DATA: &[&str] = &["kind", "source_card"];

/// The fields of a `StackItemView` that are data, not words.
pub(crate) const STACK_DATA: &[&str] = &["kind", "card", "target"];

/// A board whose view uses every kind of word it has: keywords, counters,
/// designations, choices made, a face-down permanent of each kind, a
/// battle's protector, an attack on a planeswalker, and an effect of each
/// kind that ends this turn.
fn board_position() -> GameState {
    use mtg_engine::ability::{Restriction, TapCost, Who};
    use mtg_engine::effect::TextWord;
    use mtg_engine::mechanics::face_down::FaceDown;
    use mtg_engine::state::{ContinuousEffect, ContinuousEffectKind as K, Duration};
    let restrictions = vec![
        Restriction::CantBlock,
        Restriction::CantAttackOrBlock,
        Restriction::CantBeBlocked,
        Restriction::CantBeBlockedBy(ObjectFilter::creature()),
        Restriction::AttacksEachCombatIfAble,
        Restriction::AllAbleToBlockDoSo,
        Restriction::block_additional(1),
        Restriction::block_additional(2),
        Restriction::DoesntUntap,
        Restriction::must_be_blocked_if_able(),
        Restriction::MustBeBlockedByIfAble(ObjectFilter::creature().subtype("Elf")),
        Restriction::MaxAttackersEachCombat(1),
        Restriction::CantAttack,
        Restriction::cant_attack_player(Who::You),
        Restriction::cant_attack_player(Who::Opponent),
        Restriction::cant_attack_player(Who::Any),
        Restriction::cant_attack_player(Who::TargetPlayer(0)),
        Restriction::cant_attack_player_or_planeswalkers(Who::Player(P1)),
        Restriction::AttacksPlayerIfAble(Who::Opponent),
        Restriction::MaxBlockers(2),
        Restriction::CantBlockCreatures(ObjectFilter::creature()),
        Restriction::CantBecomeUntapped,
        Restriction::CantTapFor(TapCost::Crew),
        Restriction::CantTapFor(TapCost::Saddle),
        Restriction::CantTapFor(TapCost::Teamwork),
        Restriction::CantTapFor(TapCost::Station),
        Restriction::CantBeSacrificed,
        Restriction::cant_attack_alone(),
        Restriction::CantBlockUnlessOthersBlock {
            at_least: 2,
            others: ObjectFilter::creature(),
        },
        Restriction::AttacksOnlyAlone,
        Restriction::MinBlockers(3),
        Restriction::BlocksIfAble,
        Restriction::BlocksEachIfAble(ObjectFilter::creature()),
        Restriction::BlocksEachIfAble(ObjectFilter::attached()),
        Restriction::CantBeRegenerated,
        Restriction::AssignsNoCombatDamage,
        Restriction::abilities_cant_be_activated(),
        Restriction::BlockAnyNumber,
        Restriction::cant_attack_unless_defending_player_controls(ObjectFilter::creature()),
        Restriction::AttacksPlaneswalkerIfAble(ObjectFilter::creature()),
        Restriction::CantBeTurnedFaceUp,
        Restriction::CantBecomeSuspected,
        Restriction::Goaded,
    ];
    // What effects say of the Angel (`Effect::rule_about`), and shields.
    let it = || Objects::Target(0);
    let fixed = |from, to| StaticAbility::DamageCantBePrevented {
        from,
        to,
        combat_only: false,
        or_redirected: true,
    };
    let mut effects: Vec<Effect> = restrictions
        .into_iter()
        .map(|restriction| Effect::restrict(it(), restriction))
        .collect();
    effects.extend([
        Effect::exile_instead_of_dying(it()),
        Effect::exile_instead_of_graveyard(it()),
        Effect::exile_instead_of_leaving(it()),
        Effect::damage_by_cant_be_prevented(it()),
        Effect::rule_about(it(), |them| fixed(Some(them), None)),
        Effect::rule_about(it(), |them| fixed(None, Some(them))),
        Effect::rule_about(it(), |filter| StaticAbility::AdditionalLoyaltyActivation {
            filter,
        }),
        Effect::rule_about(it(), |filter| StaticAbility::LoyaltyActivationsEachTurn {
            filter,
            times: 2,
        }),
        DamageShield::to(DamageTo::Target(0)).combat().effect(),
        DamageShield::to(DamageTo::Target(0)).effect(),
        DamageShield::to(DamageTo::Target(0))
            .next(Amount::Fixed(3))
            .effect(),
        DamageShield::dealt_by(it()).combat().effect(),
        DamageShield::dealt_by(it()).effect(),
    ]);
    let everything = CardDefinition::instant(OracleId::new("test-everything"), "Everything", "{W}")
        .spell(vec![TargetSpec::creature()], Effect::seq(effects));
    let mut s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, RAL_CRACKLING_WIT])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 2)
        .card_in_hand(P0, everything)
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let spell = s.find_in_hand_named(P0, "Everything").unwrap();
    s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let ral = s.find_on_battlefield(P1, &RAL_CRACKLING_WIT).unwrap();
    let bears: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == P0 && o.card.oracle_id == Some(BEAR_CUB)
        })
        .collect();
    {
        let o = s.objects.get_mut(&angel).unwrap();
        o.solved = true;
        o.suspected = true;
        o.renowned = true;
        o.harnessed = true;
        o.saddled = true;
        o.chosen_creature_type = Some("Elf".into());
        o.chosen_secretly_by = Some(P0);
        o.chosen_color = Some(Color::Red);
        o.chosen_name = Some("Lightning Bolt".into());
        o.chosen_card_type = Some(CardType::Creature);
        o.chosen_number = Some(3);
        o.chosen_player = Some(P1);
        o.protector = Some(P0);
        o.attacking = Some(mtg_engine::object::AttackTarget::Planeswalker(ral));
    }
    for (bear, kind) in bears.iter().zip([
        Some(FaceDown::Morph),
        Some(FaceDown::Disguise),
        Some(FaceDown::Stated {
            power: 5,
            toughness: 5,
            artifact: true,
            subtype: None,
        }),
        None,
    ]) {
        let o = s.objects.get_mut(bear).unwrap();
        o.face_down = true;
        o.face_down_as = kind;
    }
    let p1_bear = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().controller == P1)
        .unwrap();
    s.objects.get_mut(&p1_bear).unwrap().chosen_secretly_by = Some(P1);
    let kinds: Vec<K> = vec![
        K::ModifyPowerToughness {
            power: 2,
            toughness: -1,
        },
        K::GainAbility(Box::new(Ability::Keyword(Keyword::DoubleStrike))),
        K::ControlChange { player: P1 },
        K::Characteristics(Default::default()),
        K::SwitchPowerToughness,
        K::RegenerationShield,
        K::ChangeText {
            from: TextWord::Color(Color::Red),
            to: TextWord::CreatureType("Elf".into()),
        },
        K::ExileAsItResolves {
            counters: vec![],
            plotted: false,
            if_you_do: None,
            may: None,
        },
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        s.continuous_effects.push(ContinuousEffect {
            kind,
            affected: vec![angel],
            duration: Duration::UntilEndOfTurn,
            timestamp: 1000 + i as u64,
            origin: None,
            key: None,
        });
    }
    s
}

/// Every word of the board view, for each viewer, is one whole message
/// from the catalog or a card's own words.
#[test]
fn the_board_view_words_all_come_from_the_catalog() {
    let s = board_position();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let pseudo = Language::pseudo();
    for viewer in [None, Some(P0), Some(P1)] {
        let view = i18n::with_language(&pseudo, || queries::board_view_for(&s, viewer));
        let v = &view[&angel.0];
        assert!(v.temporary.len() > 50, "{:?}", v.temporary);
        assert_eq!(v.chosen.len(), 6, "{:?}", v.chosen);
        assert_eq!(v.designations.len(), 5);
        assert!(v.attacks.is_some() && v.protector_label.is_some());
        assert_json_localized(
            &format!("board_view (viewer {viewer:?})"),
            &serde_json::to_value(&view).unwrap(),
            BOARD_DATA,
        );
    }
    // English, as before the catalog.
    let view = queries::board_view_for(&s, Some(P0));
    let v = &view[&angel.0];
    assert!(v.temporary.contains(&"+2/-1".to_string()));
    assert!(v.temporary.contains(&"double strike".to_string()));
    assert!(v.keyword_names.contains(&"flying".to_string()));
    assert!(
        v.chosen
            .contains(&"chosen creature type: Elf, chosen secretly".to_string())
    );
    assert!(
        v.chosen
            .contains(&"chosen player: your opponent".to_string())
    );
    assert!(v.chosen.contains(&"chosen card type: creature".to_string()));
    assert_eq!(v.protector_label.as_deref(), Some("protected by you"));
    assert_eq!(v.attacks.as_deref(), Some("attacks Ral, Crackling Wit"));
    let faces: Vec<String> = view.values().filter_map(|v| v.face_down.clone()).collect();
    for face in [
        "a face-down 2/2 creature, morph",
        "a face-down 2/2 creature with ward {2}, disguise",
        "a face-down 5/5 artifact creature, with stated characteristics",
        "a face-down card",
    ] {
        assert!(faces.contains(&face.to_string()), "{faces:?}");
    }
}

/// Every word of a card's summary is from the catalog or the card's own.
#[test]
fn card_summaries_are_localized() {
    let pseudo = Language::pseudo();
    for card in [SERRA_ANGEL, RAL_CRACKLING_WIT, LIGHTNING_BOLT, BEAR_CUB] {
        let def = mtg_engine::cards::card(&card).unwrap();
        let summary = i18n::with_language(&pseudo, || queries::card_summary(&def));
        assert_json_localized(
            "card_summary",
            &serde_json::to_value(&summary).unwrap(),
            &["oracle_id", "mana_cost", "types", "subtypes", "supertypes"],
        );
    }
}

/// Positions whose effects view uses its kinds of words: an effect on a
/// player for the rest of the game, an emblem, a delayed trigger with and
/// without printed text, an effect waiting for the next spell, and the
/// rule changes kept on a player.
fn effects_positions() -> Vec<GameState> {
    use mtg_engine::state::DelayedAt;
    let mut out = vec![];
    // Screaming Nemesis: "they can't gain life for the rest of the game".
    let s = Scenario::new()
        .battlefield(P0, &[SCREAMING_NEMESIS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let nemesis = s.find_on_battlefield(P0, &SCREAMING_NEMESIS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(nemesis)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let mut resolved = resolve_top(&s);
    out.push(resolved.clone());
    // The same effect without the card's text: the engine's words.
    for e in &mut resolved.continuous_effects {
        e.origin = None;
    }
    out.push(resolved);
    // Ral's emblem, with the text of the ability that made it and without.
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CRACKLING_WIT])
        .counters(P0, &RAL_CRACKLING_WIT, CounterKind::Loyalty, 6)
        .unknown_library(P0, 5)
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_CRACKLING_WIT).unwrap();
    let index = ability_index(&s, ral, "Draw three cards. You get an emblem");
    let s = activate(&s, P0, ral, index, vec![], Payment::default()).unwrap();
    let mut emblem = resolve_top(&s);
    out.push(emblem.clone());
    for id in emblem.command.clone() {
        emblem.objects.get_mut(&id).unwrap().origin = None;
    }
    out.push(emblem);
    // Delayed triggers: one with its text, then one of each kind without.
    let drawer = CardDefinition::creature(
        OracleId::new("test-delayed-drawer"),
        "Test Delayed Drawer",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::delayed(DelayedAt::NextEndStep, Effect::draw(1)),
        )
        .with_text("{T}: Draw a card at the beginning of the next end step."),
    );
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .permanent(P0, drawer)
        .unknown_library(P0, 3)
        .build();
    let id = s
        .find_on_battlefield_named(P0, "Test Delayed Drawer")
        .unwrap();
    let mut s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    out.push(s.clone());
    let template = s.delayed_triggers[0].clone();
    s.delayed_triggers.clear();
    for at in [
        DelayedAt::NextEndStep,
        DelayedAt::EndOfCombat,
        DelayedAt::NextUpkeep,
        DelayedAt::NextCleanup,
        DelayedAt::LoseControlOfSource,
        DelayedAt::YouNextCast(ObjectFilter::creature()),
        DelayedAt::TapsForManaThisTurn(mtg_engine::state::TapsForMana {
            who: Who::You,
            what: ObjectFilter::creature(),
        }),
        DelayedAt::TapsForManaThisTurn(mtg_engine::state::TapsForMana {
            who: Who::Any,
            what: ObjectFilter::creature(),
        }),
        DelayedAt::EndStepOfYourNextTurn,
        DelayedAt::NextEndStepOf(PlayerRef::Specific(P1)),
        DelayedAt::NextEndStepOf(PlayerRef::Controller),
    ] {
        let mut d = template.clone();
        d.at = at;
        d.origin = None;
        s.delayed_triggers.push(d);
    }
    out.push(s);
    // Overmaster: the next instant or sorcery spell can't be countered.
    let s = Scenario::new()
        .hand(P0, &[OVERMASTER])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 2)
        .build();
    out.push(resolve_top(&cast(
        &s,
        P0,
        &OVERMASTER,
        vec![],
        Payment::from_pool(),
    )));
    // Rule changes kept on the players.
    let mut s = Scenario::new().build();
    for (i, p) in s.players.iter_mut().enumerate() {
        p.turns_to_skip = i as u32 + 1;
        p.combat_phases_to_skip = 2 - i as u32;
        p.skip_next = vec![Step::Upkeep];
    }
    out.push(s);
    out
}

/// Every word of the effects view, for each viewer, is one whole message
/// from the catalog or a card's own words; so is each duration's.
#[test]
fn the_effects_view_words_all_come_from_the_catalog() {
    use mtg_engine::state::Duration;
    let pseudo = Language::pseudo();
    for (i, s) in effects_positions().iter().enumerate() {
        for viewer in [None, Some(P0), Some(P1)] {
            let view = i18n::with_language(&pseudo, || queries::effects_view(s, viewer));
            assert!(!view.is_empty(), "position {i}");
            assert_json_localized(
                &format!("position {i}, viewer {viewer:?}: effects_view"),
                &serde_json::to_value(&view).unwrap(),
                EFFECTS_DATA,
            );
        }
    }
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let durations = [
        Duration::UntilEndOfTurn,
        Duration::UntilEndOfCombat,
        Duration::Permanent,
        Duration::WhileAttached(bear),
        Duration::UntilYourNextTurn(P1),
        Duration::UntilCast(bear),
        Duration::WhileOnBattlefield(bear),
        Duration::WhileControlledBy {
            object: bear,
            player: P0,
        },
        Duration::ThroughNextUntapStep(Some(P0)),
        Duration::ThroughNextUntapStep(None),
        Duration::ThroughNextUntapSteps {
            player: Some(P0),
            steps: 2,
        },
        Duration::ThroughNextUntapSteps {
            player: None,
            steps: 2,
        },
        Duration::UntilNextUntapStep(Some(P1)),
        Duration::UntilNextUntapStep(None),
        Duration::UntilNextUpkeep(P0),
        Duration::UntilNextEndStep,
    ];
    for d in &durations {
        for viewer in [None, Some(P0), Some(P1)] {
            let words =
                i18n::with_language(&pseudo, || queries::effects::duration_words(&s, viewer, d));
            if let Some(why) = unlocalized(&words) {
                panic!("{d:?}, viewer {viewer:?}: {words:?} {why}");
            }
        }
    }
    // In English: "you control", never "you controls".
    let words = |d: &Duration, viewer| queries::effects::duration_words(&s, viewer, d);
    assert_eq!(
        words(&Duration::UntilYourNextTurn(P1), Some(P0)),
        "until your opponent's next turn"
    );
    assert_eq!(
        words(
            &Duration::WhileControlledBy {
                object: bear,
                player: P0
            },
            Some(P0)
        ),
        "for as long as you control Bear Cub"
    );
}

/// Every word of the stack view, for each viewer, is one whole message
/// from the catalog or a card's own words: a spell with a target, a
/// triggered ability targeting a player, an activated ability.
#[test]
fn the_stack_view_words_all_come_from_the_catalog() {
    let pseudo = Language::pseudo();
    let mut positions = vec![];
    let s = Scenario::new()
        .battlefield(P0, &[SCREAMING_NEMESIS, RAL_CRACKLING_WIT])
        .counters(P0, &RAL_CRACKLING_WIT, CounterKind::Loyalty, 6)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let nemesis = s.find_on_battlefield(P0, &SCREAMING_NEMESIS).unwrap();
    let ral = s.find_on_battlefield(P0, &RAL_CRACKLING_WIT).unwrap();
    let index = ability_index(&s, ral, "Draw three cards. You get an emblem");
    positions.push(activate(&s, P0, ral, index, vec![], Payment::default()).unwrap());
    // The Bolt, and Ral's trigger on top of it.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(nemesis)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    positions.push(s.clone());
    let s = choose_targets(&resolve_top(&resolve_top(&s)), P0, vec![Target::Player(P1)]);
    positions.push(s);
    for (i, s) in positions.iter().enumerate() {
        for viewer in [None, Some(P0), Some(P1)] {
            let view = i18n::with_language(&pseudo, || queries::stack_view(s, viewer));
            assert!(!view.is_empty(), "position {i}");
            assert_json_localized(
                &format!("position {i}, viewer {viewer:?}: stack_view"),
                &serde_json::to_value(&view).unwrap(),
                STACK_DATA,
            );
        }
    }
}

/// `i18n::localize_display`: the display data's names, type lines and
/// texts in the language's words, each face's too, a field joining faces
/// face by face when the language lacks the whole; everything else as it
/// is; in English, the data as it is.
#[test]
fn display_data_is_localized() {
    let display = serde_json::json!({
        "sets": { "tst": "Test Set" },
        "cards": {
            "fire-ice": {
                "name": "Fire // Ice",
                "type_line": "Instant // Instant",
                "text": "Fire deals 2 damage.\n//\nTap target permanent.",
                "mana_value": 4.0,
                "rarity": "uncommon",
                "faces": [
                    { "name": "Fire", "type_line": "Instant", "text": "Fire deals 2 damage." },
                    { "name": "Ice", "type_line": "Instant", "text": "Tap target permanent." },
                ],
            },
            "bear": {
                "name": "Bear",
                "type_line": "Creature — Bear",
                "text": "",
                "rarity": "common",
            },
        },
        "tokens": {
            "goblin": { "name": "Goblin", "type_line": "Token Creature — Goblin", "text": "" },
        },
    })
    .to_string();
    let words = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    let language = Language::english().with_card_text(i18n::CardText {
        names: words(&[("Fire", "Feu"), ("Ice", "Glace"), ("Goblin", "Gobelin")]),
        text: words(&[
            ("Fire deals 2 damage.", "Feu inflige 2 blessures."),
            ("Tap target permanent.", "Engagez un permanent ciblé."),
        ]),
        subtypes: Default::default(),
        images: Default::default(),
        type_lines: words(&[
            ("Instant // Instant", "Éphémère // Éphémère"),
            ("Instant", "Éphémère"),
            ("Creature — Bear", "Créature — ours"),
        ]),
    });
    let localized: serde_json::Value =
        serde_json::from_str(&i18n::with_language(&language, || {
            i18n::localize_display(&display)
        }))
        .unwrap();
    let card = &localized["cards"]["fire-ice"];
    assert_eq!(card["name"], "Feu // Glace");
    assert_eq!(card["type_line"], "Éphémère // Éphémère");
    assert_eq!(
        card["text"],
        "Feu inflige 2 blessures.\n//\nEngagez un permanent ciblé."
    );
    assert_eq!(card["faces"][1]["name"], "Glace");
    assert_eq!(card["faces"][0]["type_line"], "Éphémère");
    assert_eq!(card["faces"][0]["text"], "Feu inflige 2 blessures.");
    assert_eq!(card["mana_value"], 4.0);
    assert_eq!(card["rarity"], "uncommon");
    assert_eq!(localized["cards"]["bear"]["name"], "Bear");
    assert_eq!(localized["cards"]["bear"]["type_line"], "Créature — ours");
    assert_eq!(localized["cards"]["bear"]["text"], "");
    assert_eq!(localized["tokens"]["goblin"]["name"], "Gobelin");
    assert_eq!(localized["sets"]["tst"], "Test Set");
    assert_eq!(i18n::localize_display(&display), display);
}

/// Rule 111.4: a token named by its subtypes ("Goblin Soldier Token") reads
/// in Japanese as those subtypes and the word for "Token"; one the language
/// lacks a subtype of, and a card with the word in its text only, don't change.
#[test]
fn a_tokens_name_reads_in_japanese() {
    let japanese = japanese();
    let name = |english| i18n::with_language(&japanese, || i18n::card_name(english));
    assert_eq!(name("Soldier Token"), "兵士・トークン");
    assert_eq!(name("Goblin Soldier Token"), "ゴブリン・兵士・トークン");
    assert_eq!(name("Nonsense Token"), "Nonsense Token");
    assert_eq!(i18n::card_name("Soldier Token"), "Soldier Token");
    let shown: serde_json::Value = serde_json::from_str(&i18n::with_language(&japanese, || {
        i18n::localize_display(mtg_engine::cards::display_json())
    }))
    .unwrap();
    let treasure = mtg_engine::cards::token_ids::TREASURE;
    assert_eq!(shown["tokens"][treasure.as_str()]["name"], "宝物・トークン");
}

/// A game in Japanese: the log, a refusal and the turn read in Japanese,
/// with the cards' names and the players' default names in Japanese too.
#[test]
fn a_game_reads_in_japanese() {
    let japanese = japanese();
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    let log = i18n::with_language(&japanese, || queries::log_text(&s));
    let bolt = i18n::with_language(&japanese, || i18n::card_name("Lightning Bolt"));
    assert_eq!(bolt, "稲妻");
    assert!(
        log.iter()
            .any(|l| l.contains("稲妻") && l.contains("プレイヤー1")),
        "{log:#?}"
    );
    assert!(
        log.iter()
            .all(|l| !l.contains("casts") && !l.contains("Player")),
        "{log:#?}"
    );
    // A refusal: lands are played, not cast.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let refusal = apply(&s, GameAction::cast(P0, forest).build(), &ApplyFlags::NONE)
        .expect_err("a land isn't cast");
    let words = i18n::with_language(&japanese, || refusal.to_string());
    assert!(!words.is_ascii(), "{words}");
}

/// The Japanese pack shows each card's image from a Japanese printing
/// where there is one (`CardText::images`, the display data's `scryfall`).
#[test]
fn japanese_display_data_shows_japanese_printings() {
    let japanese = japanese();
    let english: serde_json::Value =
        serde_json::from_str(mtg_engine::cards::display_json()).unwrap();
    let localized: serde_json::Value =
        serde_json::from_str(&i18n::with_language(&japanese, || {
            i18n::localize_display(mtg_engine::cards::display_json())
        }))
        .unwrap();
    let elves = LLANOWAR_ELVES;
    let id = elves.as_str();
    assert_eq!(localized["cards"][id]["name"], "ラノワールのエルフ");
    assert_eq!(
        localized["cards"][id]["scryfall"], "00000000-0000-0000-0000-000000000000",
        "a Japanese printing's image"
    );
    assert_ne!(
        localized["cards"][id]["scryfall"],
        english["cards"][id]["scryfall"]
    );
}
