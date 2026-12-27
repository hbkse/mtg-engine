//! The engine's words (`mtg_engine::i18n`): every word a client shows comes
//! from the message catalog (`crates/core/src/i18n/en/`) or is a card's own.
//! The catalog has every message the engine asks for and no other, and with
//! those marked (`i18n::marking_words`) each string a query gives is one
//! whole message (`common::not_from_catalog`): every query, the pending
//! decision's words, the log and refusals. The every-card sweeps
//! (`smoke_all_cards`, `queries_agreement`) check them too.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::i18n;
use mtg_engine::queries;
use mtg_engine::queries::describe::Divided;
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
    for (i, s) in turn_positions().iter().enumerate() {
        for viewer in [None, Some(P0), Some(P1)] {
            let view = i18n::marking_words(|| queries::turn_view_for(s, viewer));
            let json = serde_json::to_value(&view).unwrap();
            let mut words = vec![];
            turn_view_words(&json, "turn_view", &mut words);
            assert!(!words.is_empty());
            for (at, text) in words {
                if let Some(why) = not_from_catalog(&text) {
                    panic!("position {i}, viewer {viewer:?}: {at} = {text:?} {why}");
                }
            }
        }
    }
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
    assert_log_from_catalog("a few turns", &s);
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
    let log = i18n::marking_words(|| queries::log_text(&s));
    assert!(
        log.iter().any(|l| l == "⟦⟦a face-down spell⟧ resolves⟧"),
        "{log:#?}"
    );
    assert_log_from_catalog("face-down spell", &s);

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
    assert_log_from_catalog("a trigger", &s);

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
    assert_log_from_catalog("a replacement choice", &s);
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
        assert_prompt_from_catalog(what, &s);
    }
}

/// `action` refused in `s`, applied within `i18n::marking_words` (so words
/// rendered as the refusal is made are marked too); the refusal and its
/// reason each show as one whole message (`common::assert_refusal_from_catalog`).
fn marked_refusal(what: &str, s: &GameState, action: GameAction) -> InvalidAction {
    let e = i18n::marking_words(|| apply(s, action, &ApplyFlags::NONE).expect_err(what));
    assert_refusal_from_catalog(what, &e);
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
    let e = marked_refusal(
        "no mana",
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .build(),
    );
    assert!(matches!(e, InvalidAction::CannotPayCost { .. }), "{e}");
    let e = marked_refusal(
        "a land as Lightning Bolt's target",
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Object(mountain)])
            .payment(Payment::tap(&[mountain]))
            .build(),
    );
    assert!(matches!(e, InvalidAction::IllegalTarget { .. }), "{e}");
    let e = marked_refusal(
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
    let e = marked_refusal(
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
    let e = marked_refusal(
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
        let e = marked_refusal(what, &s, attack(id));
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
    let e = marked_refusal(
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
/// message within `i18n::marking_words` (`common::json_not_from_catalog`).
fn assert_from_catalog(what: &str, value: &impl serde::Serialize) {
    let json = serde_json::to_value(value).unwrap();
    let failures = json_not_from_catalog(what, &json);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The words of the cards a player can play and of their land plays, and
/// of attacking with enlist (rule 702.154a), all come from the catalog.
#[test]
fn the_play_and_attack_words_all_come_from_the_catalog() {
    use mtg_engine::cards::ids::*;
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[FOREST, ISLAND, LIGHTNING_BOLT])
        .build();
    let playable = i18n::marking_words(|| queries::playable_cards(&s, P0));
    assert_eq!(playable.cards.len(), 3, "the lands and the Bolt");
    assert_from_catalog("playable_cards", &playable);
    // No land play left.
    let s = play_land(&s, P0, &FOREST);
    let playable = i18n::marking_words(|| queries::playable_cards(&s, P0));
    assert_eq!(playable.land_plays.remaining, Some(0));
    assert_from_catalog("playable_cards", &playable);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COALITION_SKYKNIGHT, BEAR_CUB])
        .build();
    let attacks = i18n::marking_words(|| queries::attack_options(&s, P0));
    assert!(attacks.iter().any(|a| a.enlist_labels.is_some()));
    assert_from_catalog("attack_options", &attacks);
}

/// The words of the special actions (rule 116.2): unlocking a Room's door
/// and turning a face-down permanent face up.
#[test]
fn the_special_action_words_all_come_from_the_catalog() {
    use mtg_engine::cards::ids::*;
    let s = Scenario::new()
        .battlefield(P0, &[ROARING_FURNACE_STEAMING_SAUNA])
        .unlocked(P0, &ROARING_FURNACE_STEAMING_SAUNA, &[SplitHalf::Left])
        .build();
    let doors = i18n::marking_words(|| queries::unlock_options(&s, P0));
    assert_eq!(doors.len(), 1, "the locked door");
    assert_from_catalog("unlock_options", &doors);
    let (s, _) = crate::queries_common::face_down_craghorn(3);
    let ways = i18n::marking_words(|| queries::face_up_options(&s, P0));
    assert!(!ways.is_empty());
    assert_from_catalog("face_up_options", &ways);
}

/// The words of a pending cast as an effect resolves (rule 608.2g) and of
/// casting a card for a keyword's alternative cost face down (rules 118.9,
/// 708.4).
#[test]
fn the_casting_words_all_come_from_the_catalog() {
    use crate::queries_common::*;
    use mtg_engine::cards::ids::*;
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
    let pending = i18n::marking_words(|| queries::pending_cast(&s)).unwrap();
    assert!(pending.description.is_some());
    assert_from_catalog("pending_cast", &pending);
    let s = Scenario::new()
        .hand(P0, &[BATTERING_CRAGHORN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let craghorn = in_hand(&s, "Battering Craghorn");
    let info = i18n::marking_words(|| queries::cast_info(&s, craghorn, false)).unwrap();
    assert!(info.keyword_costs.iter().any(|k| k.face_down));
    assert_from_catalog("cast_info", &info);
}

/// Panics unless every string in `value` (a query's answer as JSON), but
/// the fields named in `data` (enum tags, oracle ids, the rules' own
/// subtype names), is one whole message from the catalog or a card's own
/// words, within `i18n::marking_words` (`common::not_from_catalog`).
pub(crate) fn assert_json_from_catalog(what: &str, value: &serde_json::Value, data: &[&str]) {
    fn walk(v: &serde_json::Value, at: &str, data: &[&str], out: &mut Vec<(String, String)>) {
        match v {
            // Nothing said.
            serde_json::Value::String(s) if s.is_empty() => {}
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
        if let Some(why) = not_from_catalog(&text) {
            panic!("{at} = {text:?} {why}");
        }
    }
}

/// The fields of a `PermanentView` that are data, not words.
pub(crate) const BOARD_DATA: &[&str] = &["types", "subtypes", "keywords", "melded"];

/// The fields of an `EffectView` that are data, not words.
pub(crate) const EFFECTS_DATA: &[&str] = &["kind", "card", "source_card"];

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
        K::Characteristics(mtg_engine::effect::CharacteristicChanges {
            add_supertypes: vec![Supertype::Legendary],
            add_types: vec![CardType::Artifact],
            add_subtypes: vec!["Food".into()],
            add_colors: vec![Color::Blue],
            all_creature_types: true,
            add_abilities: vec![Ability::Keyword(Keyword::Haste)],
            ..Default::default()
        }),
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
    for viewer in [None, Some(P0), Some(P1)] {
        let view = i18n::marking_words(|| queries::board_view_for(&s, viewer));
        let v = &view[&angel.0];
        assert!(v.temporary.len() > 50, "{:?}", v.temporary);
        assert_eq!(v.chosen.len(), 6, "{:?}", v.chosen);
        assert_eq!(v.designations.len(), 5);
        assert!(v.gained.len() >= 5, "{:?}", v.gained);
        assert!(v.attacks.is_some() && v.protector_label.is_some());
        assert_json_from_catalog(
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
fn card_summaries_come_from_the_catalog() {
    for card in [SERRA_ANGEL, RAL_CRACKLING_WIT, LIGHTNING_BOLT, BEAR_CUB] {
        let def = mtg_engine::cards::card(&card).unwrap();
        let summary = i18n::marking_words(|| queries::card_summary(&def));
        assert_json_from_catalog(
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
    // What players have.
    let mut s = Scenario::new()
        .monarch(P0)
        .initiative(P1)
        .speed(P0, 2)
        .build();
    let p = s.player_mut(P0);
    p.citys_blessing = true;
    p.enduring_story = true;
    for kind in [
        CounterKind::poison(),
        CounterKind::energy(),
        CounterKind::experience(),
        CounterKind::rad(),
    ] {
        p.counters.insert(kind, 2);
    }
    out.push(s);
    // The Ring, which has tempted a player twice.
    let mut s = Scenario::new()
        .hand(P0, &[BIRTHDAY_ESCAPE, BIRTHDAY_ESCAPE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 2)
        .build();
    for _ in 0..2 {
        s = resolve_top(&cast(
            &s,
            P0,
            &BIRTHDAY_ESCAPE,
            vec![],
            Payment::from_pool(),
        ));
    }
    out.push(s);
    out
}

/// Every word of the effects view, for each viewer, is one whole message
/// from the catalog or a card's own words; so is each duration's.
#[test]
fn the_effects_view_words_all_come_from_the_catalog() {
    use mtg_engine::state::Duration;
    for (i, s) in effects_positions().iter().enumerate() {
        for viewer in [None, Some(P0), Some(P1)] {
            let view = i18n::marking_words(|| queries::effects_view(s, viewer));
            assert!(!view.is_empty(), "position {i}");
            assert_json_from_catalog(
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
            let words = i18n::marking_words(|| queries::effects::duration_words(&s, viewer, d));
            if let Some(why) = not_from_catalog(&words) {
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
            let view = i18n::marking_words(|| queries::stack_view(s, viewer));
            assert!(!view.is_empty(), "position {i}");
            assert_json_from_catalog(
                &format!("position {i}, viewer {viewer:?}: stack_view"),
                &serde_json::to_value(&view).unwrap(),
                STACK_DATA,
            );
        }
    }
}

/// The same of every card that divides something, wherever its words are: a
/// spell, a mode, an activated or a triggered ability.
#[test]
fn every_card_that_divides_says_what() {
    let mut dividing = 0;
    let mut unnamed = vec![];
    let mut check = |card: &str, targets: &[TargetSpec], effect: &Effect| {
        if targets.iter().any(|spec| spec.divided_total().is_some()) {
            dividing += 1;
            if Divided::by(effect).is_none() {
                unnamed.push(card.to_string());
            }
        }
    };
    for (id, name) in &cards::implemented() {
        let card = cards::card(id).unwrap_or_else(|| panic!("{name}"));
        for ability in &card.abilities {
            match ability {
                Ability::Spell(a) => {
                    check(&card.name, &a.targets, &a.effect);
                    for m in &a.modes {
                        check(&card.name, &m.targets, &m.effect);
                    }
                }
                Ability::Activated(a) => {
                    check(&card.name, &a.targets, &a.effect);
                    for m in &a.modes {
                        check(&card.name, &m.targets, &m.effect);
                    }
                }
                Ability::Triggered(a) => check(&card.name, &a.targets, &a.effect),
                _ => {}
            }
        }
    }
    assert!(dividing > 50, "only {dividing} found");
    assert!(unnamed.is_empty(), "divide something unnamed: {unnamed:?}");
}

/// Rules 603.7 / 603.12: a delayed or reflexive triggered ability is told in
/// its creator's sentence about it wherever a client shows it: waiting for
/// its moment, waiting to go on the stack, asking its target and on the
/// stack, with its creator's card, though that has left the stack.
#[test]
fn a_delayed_trigger_is_told_in_its_creators_words() {
    use mtg_engine::queries::EffectViewKind as Kind;
    const FISSURE: &str = "When that creature dies this turn, you earthbend 4.";
    let s = Scenario::new()
        .battlefield(P0, &[BEIFONGS_BOUNTY_HUNTERS, GRIZZLY_BEARS, SWAMP])
        .hand(P0, &[FATAL_FISSURE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let shown = |s: &GameState, kind: Kind| {
        let view = queries::effects_view(s, Some(P0));
        let found = view.into_iter().find(|v| v.kind == kind);
        found.map(|v| (v.text, v.source_card))
    };
    let fissure = || Some((FISSURE.to_string(), Some(FATAL_FISSURE)));

    let paid = Payment::from_pool;
    let s = resolve_top(&cast(&s, P0, &FATAL_FISSURE, vec![bears], paid()));
    assert_eq!(shown(&s, Kind::DelayedTrigger), fissure());

    // Both abilities trigger as the creature dies, each asking its target.
    let mut s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, vec![bears], paid()));
    let mut asked = vec![];
    while let Some(request) = queries::request(&s) {
        let asker = request.asker.expect("what asks is shown");
        assert_eq!(asker.index, s.stack.len(), "on top of the stack");
        let words = request.words.expect("the question");
        assert_eq!(words.detail, asker.text, "the question has its words");
        let other = shown(&s, Kind::WaitingTrigger);
        // The other one is in sight until it's asked itself.
        assert_eq!(other.is_some(), asked.is_empty());
        if asker.card == Some(BEIFONGS_BOUNTY_HUNTERS) && asked.is_empty() {
            assert_eq!(other, fissure());
        }
        if asker.card == Some(FATAL_FISSURE) {
            assert_eq!(asker.text.as_deref(), Some(FISSURE));
        }
        asked.push(asker.card);
        s = choose_targets(&s, P0, vec![Target::Object(swamp)]);
    }
    asked.sort();
    let mut both = vec![Some(FATAL_FISSURE), Some(BEIFONGS_BOUNTY_HUNTERS)];
    both.sort();
    assert_eq!(asked, both);
    let texts = queries::stack_view(&s, Some(P0)).into_iter();
    assert!(texts.clone().any(|i| i.text.as_deref() == Some(FISSURE)));
    assert_eq!(texts.count(), 2);

    // A save has the words too.
    let again: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(
        queries::stack_view(&again, Some(P0)),
        queries::stack_view(&s, Some(P0))
    );
}

/// Rules 114.1 / 114.3: an emblem has no name, so it goes by what made it
/// wherever a client shows it, with that one's card and the words that make
/// the emblem, though it was made by the way (rule 701.27i): so do its
/// triggered abilities, asking a target and waiting to.
#[test]
fn an_emblem_goes_by_what_made_it() {
    use mtg_engine::queries::EffectViewKind as Kind;
    const SEPHIROTH: OracleId = SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL;
    const NAME: &str = "Emblem (Sephiroth, One-Winged Angel)";
    let settle = |mut s: GameState| {
        while s.pending.is_some() || !s.stack.is_empty() {
            s = match s.pending {
                Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
                None => resolve_top(&s),
            };
        }
        s
    };
    let s = Scenario::new()
        .battlefield(P0, &[SEPHIROTH])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, HILL_GIANT])
        .hand(P0, &[PYROCLASM, DAY_OF_JUDGMENT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    let shown = |s: &GameState, kind: Kind| {
        let view = queries::effects_view(s, Some(P0));
        view.into_iter().find(|v| v.kind == kind).unwrap()
    };
    let emblem = shown(&s, Kind::Emblem);
    assert_eq!(emblem.label, NAME);
    assert!(emblem.text.contains("you get an emblem with"), "{emblem:?}");
    let s = cast(&s, P0, &DAY_OF_JUDGMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let asker = queries::request(&s).unwrap().asker.unwrap();
    assert_eq!(asker.source_name.as_deref(), Some(NAME));
    assert_eq!(asker.card, Some(SEPHIROTH));
    let waits = shown(&s, Kind::WaitingTrigger);
    assert_eq!(waits.source_name.as_deref(), Some(NAME));
    assert_eq!(waits.source_card, Some(SEPHIROTH));
}

/// Rules 101.4 / 608.2: a question a spell asks each player in turn, before
/// it does anything more, comes with the spell, and with its words for what
/// one may do, for either player's view.
#[test]
fn a_question_asked_in_the_middle_comes_with_what_asks_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TURTLES_IN_TIME])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &TURTLES_IN_TIME,
        vec![],
        Payment::from_pool(),
    ));
    for player in [P0, P1] {
        for viewer in [P0, P1] {
            let request = queries::request_for(&s, Some(viewer)).expect("a question");
            assert_eq!(request.player, player);
            let asker = request.asker.expect("what asks it");
            assert_eq!(asker.card, Some(TURTLES_IN_TIME));
            let words = request.words.expect("its words").text;
            assert_eq!(
                words,
                "Shuffle their hand and graveyard into their library, then each player who \
                 does draws seven cards."
            );
        }
        s = option(&s, player, 0);
    }
    assert_eq!(s.pending, None);
    assert_eq!(s.asked_by, None, "nothing asks any more");
}

/// A part of a card's definition, by its key in the JSON, with the name of
/// the card or face and the text of the ability it's in.
struct Part {
    key: String,
    face: String,
    text: Option<String>,
    value: serde_json::Value,
}

/// The parts of `v` with one of these keys, however deep.
fn parts(v: &serde_json::Value, keys: &[&str], face: &str, text: Option<&str>) -> Vec<Part> {
    use serde_json::Value;
    let mut out = vec![];
    match v {
        Value::Object(fields) => {
            // A face, or a token's own definition.
            let own = |key: &str| fields.get(key).and_then(Value::as_str);
            let is_card = fields.contains_key("oracle_id");
            let face = own("name").filter(|_| is_card).unwrap_or(face);
            let text = own("text").or(text.filter(|_| !is_card));
            for (key, value) in fields {
                if keys.contains(&key.as_str()) {
                    out.push(Part {
                        key: key.clone(),
                        face: face.to_string(),
                        text: text.map(String::from),
                        value: value.clone(),
                    });
                }
                out.extend(parts(value, keys, face, text));
            }
        }
        Value::Array(all) => out.extend(all.iter().flat_map(|v| parts(v, keys, face, text))),
        _ => {}
    }
    out
}

/// Every card's definition as JSON, with its id and name.
fn every_definition() -> impl Iterator<Item = (OracleId, String, serde_json::Value)> {
    cards::implemented().into_iter().map(|(id, name)| {
        let def = cards::card(&id).expect("an implemented card");
        let json = definition_json(&def);
        (id, name, json)
    })
}

/// Rule 608.2d: each option of every "your choice of" on every card has
/// words of its own, and no two of one choice the same.
#[test]
fn every_option_of_a_choice_has_its_own_words() {
    use mtg_engine::queries::describe::{describe_option, in_full};
    let mut wrong = vec![];
    for (_, name, json) in every_definition() {
        for choice in parts(&json, &["ChoiceOf"], &name, None) {
            let options: Vec<Effect> = serde_json::from_value(choice.value).expect("options");
            let labels: Vec<Option<String>> = options
                .iter()
                .map(|option| in_full(|| describe_option(option)))
                .collect();
            let distinct: BTreeSet<_> = labels.iter().collect();
            if labels.contains(&None) || distinct.len() < labels.len() {
                wrong.push(format!("{name}: {labels:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Rules 603.7 / 603.12 / 106.6: every triggered ability a spell or ability
/// on any card creates has its creator's printed words
/// (`queries::created_ability_text`), never the engine's for its steps.
#[test]
fn every_created_triggered_ability_has_printed_words() {
    use mtg_engine::state::{CreatedBy, EffectOrigin, TriggersWhen};
    let created = ["Delayed", "ReflexiveTrigger", "ReflexiveModalTrigger"];
    let (mut checked, mut wrong) = (0, vec![]);
    for (id, name, json) in every_definition() {
        for part in parts(&json, &created, &name, None) {
            let when = match part.key.as_str() {
                "Delayed" => {
                    let at = serde_json::from_value(part.value["at"].clone());
                    TriggersWhen::Delayed(at.expect("when it triggers"))
                }
                _ => TriggersWhen::Reflexive,
            };
            let own_targets = part.value["targets"].as_array();
            let by = CreatedBy {
                origin: EffectOrigin {
                    source: ObjectId::NONE,
                    name: part.face,
                    oracle_id: Some(id.clone()),
                    text: part.text,
                },
                when,
            };
            checked += 1;
            if queries::created_ability_text(&by, own_targets.is_some_and(|t| !t.is_empty()))
                .is_none_or(|text| unreadable(&text).is_some())
            {
                wrong.push(format!("{name}: {:?}", by.when));
            }
        }
    }
    assert!(checked > 1000, "only {checked} found");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every ability of every card is told in full (`queries::abilities`): in
/// the engine's words, or its card's where the engine has none.
#[test]
fn every_ability_of_every_card_is_told_in_full() {
    // The combined back face of a meld pair is never in a hand (713.1b).
    let all: Vec<OracleId> = cards::implemented()
        .into_iter()
        .map(|(id, _)| id)
        .filter(|id| !cards::card(id).is_some_and(|c| c.is_meld_back_face()))
        .collect();
    let mut wrong = vec![];
    for some in all.chunks(200) {
        let s = Scenario::new().hand(P0, some).build();
        for id in &s.player(P0).hand {
            for ability in queries::abilities(&s, *id, None) {
                if let Some(why) = unreadable(&ability.description) {
                    let name = &s.object(*id).unwrap().card.name;
                    wrong.push(format!("{name}: {:?} {why}", ability.description));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
