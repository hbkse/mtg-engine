//! Smoke test for every implemented card: each is put into a sandbox
//! position (plenty of mana, creatures and planeswalkers on both sides,
//! cards in every zone), played or cast with the first legal choices, its
//! activated abilities activated, and the game driven forward through
//! whatever decisions come up with generic answers. It asserts that nothing
//! panics and that every state along the way is consistent (zones agree
//! with objects, and the state round-trips through JSON unchanged).
//!
//! With `CARDS_SINCE`, every step is also checked for hidden information a
//! player is sent (`visibility::check`), which takes 30 times longer.
//!
//! It doesn't check what a card does (its behaviour test does); it catches
//! engine changes that break old cards, which behaviour tests only cover
//! one card at a time.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::zone::Zone;
use mtg_engine::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The sandbox: P0 to act in their first main phase with a pool of every
/// color, the card under test in hand or on the battlefield, and something
/// to target everywhere.
fn sandbox(card: &OracleId, on_battlefield: bool) -> GameState {
    sandbox_face(card, on_battlefield, false)
}

/// The sandbox, with a double-faced card on the battlefield back face up
/// if `transformed` (rule 712.6c-e: then it has only that face's
/// characteristics).
fn sandbox_face(card: &OracleId, on_battlefield: bool, transformed: bool) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SIEGE_WURM, FOREST, ISLAND])
        .battlefield(P1, &[BEAR_CUB, SIEGE_WURM, PLAINS, SWAMP])
        .hand(P0, &[FOREST, BEAR_CUB])
        .hand(P1, &[MOUNTAIN, BEAR_CUB])
        .graveyard(P0, &[BEAR_CUB, BURST_LIGHTNING, FOREST])
        .graveyard(P1, &[BEAR_CUB, BURST_LIGHTNING, PLAINS])
        .library(P0, &[FOREST; 12])
        .library(P1, &[PLAINS; 12]);
    for mana in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ] {
        sc = sc.mana(P0, mana, 8);
    }
    let flips = mtg_engine::cards::card(card).is_some_and(|c| c.flip.is_some());
    sc = if on_battlefield && transformed && flips {
        sc.battlefield_flipped(P0, std::slice::from_ref(card))
    } else if on_battlefield && transformed {
        sc.battlefield_transformed(P0, std::slice::from_ref(card))
    } else if on_battlefield {
        let sc = sc.battlefield(P0, std::slice::from_ref(card));
        // Rule 709.5: a Room's halves have their abilities only unlocked.
        if mtg_engine::cards::card(card).is_some_and(|c| c.is_room()) {
            sc.unlocked(P0, card, &SplitHalf::BOTH)
        } else {
            sc
        }
    } else {
        sc.hand(P0, std::slice::from_ref(card))
    };
    sc.build()
}

/// The consistency every state must keep (cheap: checked at every step).
fn check(s: &GameState, what: &str) {
    for p in &s.players {
        for (zone, ids) in [
            (Zone::Library(p.id), &p.library),
            (Zone::Hand(p.id), &p.hand),
            (Zone::Graveyard(p.id), &p.graveyard),
        ] {
            for id in ids {
                let obj = s
                    .object(*id)
                    .unwrap_or_else(|| panic!("{what}: {zone:?} lists missing object {id}"));
                assert_eq!(
                    obj.zone, zone,
                    "{what}: {} is listed in the wrong zone",
                    obj.card.name
                );
            }
        }
    }
    for id in s.battlefield.iter().chain(&s.exile) {
        assert!(s.object(*id).is_some(), "{what}: missing object {id}");
    }
}

/// The state round-trips through JSON unchanged (what the frontends rely
/// on); checked once per run, on the last state.
fn round_trip(s: &GameState, what: &str) {
    let json = serde_json::to_string(s).unwrap_or_else(|e| panic!("{what}: serialize: {e}"));
    let back: GameState =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("{what}: deserialize: {e}"));
    assert!(
        back == *s,
        "{what}: the state doesn't round-trip through JSON"
    );
}

/// The first legal choice for each target spec, if every required one has
/// one.
fn first_targets(
    s: &GameState,
    specs: &[TargetSpec],
    source: Option<ObjectId>,
) -> Option<Vec<Target>> {
    let mut out = vec![];
    for spec in specs {
        match s.legal_targets(spec, P0, source).into_iter().next() {
            Some(t) => out.push(t),
            None if spec.optional => {}
            None => return None,
        }
    }
    Some(out)
}

/// Generic answers to try for a pending decision, in order.
fn answers(s: &GameState, player: PlayerId) -> Vec<GameAction> {
    let mut out = vec![
        GameAction::PayCost {
            player,
            payment: None,
        },
        GameAction::ChooseOption { player, option: 0 },
        GameAction::ChooseOption { player, option: 1 },
        GameAction::ChooseObjects {
            player,
            objects: vec![],
        },
        GameAction::ChooseTargets {
            player,
            targets: vec![],
        },
        GameAction::ChooseName {
            player,
            name: "Bear Cub".into(),
        },
        GameAction::ChooseName {
            player,
            name: "Elf".into(),
        },
        GameAction::KeepHand { player },
        GameAction::declare_attackers(player, vec![]).build(),
        GameAction::declare_blockers(player, vec![]).build(),
    ];
    // Some decisions need objects or targets: offer the first ones of each
    // kind the player could plausibly pick.
    let hand: Vec<ObjectId> = s.player(player).hand.clone();
    for n in 1..=hand.len().min(3) {
        out.push(GameAction::ChooseObjects {
            player,
            objects: hand[..n].to_vec(),
        });
    }
    let mine: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).is_some_and(|o| o.controller == player))
        .collect();
    for id in mine.iter().take(3) {
        out.push(GameAction::ChooseObjects {
            player,
            objects: vec![*id],
        });
    }
    if let Some(Decision::TriggerTargets { specs, .. }) = &s.pending {
        let src = s.pending_triggers.first().map(|t| t.source);
        if let Some(t) = first_targets(s, specs, src) {
            out.push(GameAction::ChooseTargets { player, targets: t });
        }
    }
    out
}

/// Drives the game up to `steps` actions: answers decisions generically and
/// passes priority, checking every state. Stops early when stuck.
fn drive(mut s: GameState, steps: usize, what: &str) -> GameState {
    for _ in 0..steps {
        if s.is_finished() {
            break;
        }
        let next = if let Some(decision) = &s.pending {
            let player = decision_player(decision);
            // The answers refused say why in words, too.
            answers(&s, player)
                .into_iter()
                .find_map(|a| match apply(&s, a, &ApplyFlags::NONE) {
                    Ok(n) => Some(n),
                    Err(e) => {
                        assert_readable(&format!("{what}: error"), &e.to_string());
                        assert_refusal_from_catalog(what, &e);
                        None
                    }
                })
        } else if let Some(p) = s.priority {
            apply(
                &s,
                GameAction::PassPriority { player: p },
                &ApplyFlags::NONE,
            )
            .ok()
        } else {
            None
        };
        match next {
            Some(n) => {
                check(&n, what);
                if let Some(d) = &n.pending {
                    let json = serde_json::to_value(d).expect("a decision serializes");
                    assert_json_readable(&format!("{what}: pending decision"), &json);
                    let labels = queries::choice_labels(&n);
                    for label in &labels {
                        assert_readable(&format!("{what}: choice label"), label);
                    }
                    // The display order shows each label at most once (one
                    // the decision refuses now is left out), and some
                    // label when there are any.
                    let order = queries::choice_order(&n);
                    let mut sorted = order.clone();
                    sorted.sort_unstable();
                    sorted.dedup();
                    assert!(
                        sorted.len() == order.len()
                            && order.iter().all(|o| *o < labels.len())
                            && (labels.is_empty() || !order.is_empty()),
                        "{what}: choice_order {order:?} lists labels of {labels:?} at most once"
                    );
                }
                assert_prompt_readable(what, &n);
                s = n;
            }
            None => break,
        }
    }
    round_trip(&s, what);
    // The log keeps every line, so the last state's covers the whole run.
    for line in mtg_engine::queries::log_text(&s) {
        assert_readable(&format!("{what}: log"), &line);
    }
    // Each log line is one whole message from the catalog.
    assert_log_from_catalog(what, &s);
    s
}

fn decision_player(d: &Decision) -> PlayerId {
    serde_json::to_value(d)
        .ok()
        .and_then(|v| {
            let inner = v.as_object()?.values().next()?.clone();
            inner.get("player")?.as_u64()
        })
        .map_or(P0, |p| PlayerId(p as u8))
}

/// Plays or casts the card from hand (a modal double-faced card's back
/// face with `back_face`, rule 712.8b; a split card's `half`, 709.3),
/// then drives the game.
fn play_from_hand(card: &OracleId, name: &str, back_face: bool, half: Option<SplitHalf>) -> bool {
    let s = sandbox(card, false);
    let Some(id) = s.find_in_hand(P0, card) else {
        return false;
    };
    let front = s.object(id).unwrap().card.clone();
    let def = if back_face {
        match front.back_face_definition() {
            Some(back) => std::sync::Arc::new(back.clone()),
            None => return false,
        }
    } else if let Some(half) = half {
        std::sync::Arc::new(front.with_halves(&[half]))
    } else {
        front
    };
    let what = format!(
        "{name} (cast{}{})",
        if back_face { ", back face" } else { "" },
        half.map(|h| format!(", {h:?} half")).unwrap_or_default()
    );
    let played = if def.is_land() {
        apply(
            &s,
            GameAction::play_land(P0, id).back_face(back_face).build(),
            &ApplyFlags::NONE,
        )
        .ok()
    } else {
        [None, Some(0)].into_iter().find_map(|mode| {
            let specs = def.cast_target_specs_kicked(mode, false).ok()?;
            let targets = first_targets(&s, &specs, Some(id))?;
            let cast = GameAction::cast(P0, id)
                .targets(targets)
                .mode(mode)
                .x(if def.mana_cost.as_ref().is_some_and(|c| c.x_count() > 0) {
                    2
                } else {
                    0
                })
                .back_face(back_face);
            let cast = match half {
                Some(half) => cast.half(half),
                None => cast,
            };
            apply(&s, cast.build(), &ApplyFlags::NONE).ok()
        })
    };
    let Some(s) = played else { return false };
    check(&s, &what);
    drive(s, 12, &what);
    true
}

/// Activates each of the permanent's activated abilities in turn (with its
/// back face up if `transformed`).
fn activate_on_battlefield(card: &OracleId, name: &str, transformed: bool) {
    let s = sandbox_face(card, true, transformed);
    let Some(id) = s.find_on_battlefield(P0, card) else {
        return;
    };
    // Summoning sickness shouldn't hide {T} abilities from the test.
    let s = {
        let mut s = s;
        let turn = s.turn.number;
        if let Some(o) = s.objects.get_mut(&id) {
            o.zone_entered_turn = turn.saturating_sub(1);
        }
        s
    };
    let abilities = s.abilities_of(id);
    for (i, ability) in abilities.iter().enumerate() {
        let Ability::Activated(a) = ability else {
            continue;
        };
        let what = format!(
            "{name} ({}ability {i})",
            if transformed { "back face " } else { "" }
        );
        let Some(targets) = first_targets(&s, &a.targets, Some(id)) else {
            continue;
        };
        let activated = [0, 1].into_iter().find_map(|x| {
            apply(
                &s,
                GameAction::activate(P0, id, i)
                    .targets(targets.clone())
                    .x(x)
                    .mana_choice(ManaType::Green)
                    .build(),
                &ApplyFlags::NONE,
            )
            .ok()
        });
        if let Some(next) = activated {
            check(&next, &what);
            drive(next, 12, &what);
        }
    }
}

/// Runs the cards whose index is `shard` modulo `SHARDS` (the test harness
/// runs the shards in parallel).
fn smoke(shard: usize) {
    let cards = sweep_cards();
    let mut failures = vec![];
    let mine: Vec<_> = cards.iter().skip(shard).step_by(SHARDS).collect();
    let mut played = 0;
    for (id, name) in &mine {
        // Rule 713.1b: a meld pair's combined back face exists only as a
        // melded permanent, on the battlefield with both its cards (when
        // both are implemented).
        if let Some(card) = mtg_engine::cards::card(id).filter(|c| c.is_meld_back_face()) {
            let result = catch_unwind(AssertUnwindSafe(|| {
                if mtg_engine::mechanics::meld::melded_permanent(&card).is_some() {
                    activate_on_battlefield(id, name, false);
                }
            }));
            if let Err(e) = result {
                failures.push(format!("{name}: {e:?}"));
            }
            continue;
        }
        let result = catch_unwind(AssertUnwindSafe(|| {
            // Rule 709.3: a split card is cast as either half.
            let halves: Vec<Option<SplitHalf>> =
                if mtg_engine::cards::card(id).is_some_and(|c| c.is_room()) {
                    SplitHalf::BOTH.into_iter().map(Some).collect()
                } else {
                    vec![None]
                };
            for half in halves {
                if play_from_hand(id, name, false, half) {
                    played += 1;
                }
            }
            activate_on_battlefield(id, name, false);
            // Rules 712.6c-e / 712.8b: a double-faced card's other face.
            if mtg_engine::cards::card(id).is_some_and(|c| c.is_double_faced()) {
                play_from_hand(id, name, true, None);
                activate_on_battlefield(id, name, true);
            }
            // Rule 710.1b: a flip card's bottom half.
            if mtg_engine::cards::card(id).is_some_and(|c| c.flip.is_some()) {
                activate_on_battlefield(id, name, true);
            }
        }));
        if let Err(e) = result {
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            failures.push(format!("{name}: {msg}"));
        }
    }
    eprintln!(
        "shard {shard}: {played} of {} cards played or cast",
        mine.len()
    );
    assert!(
        failures.is_empty(),
        "{} of {} cards broke the game:\n{}",
        failures.len(),
        mine.len(),
        failures.join("\n")
    );
}

const SHARDS: usize = 16;

macro_rules! shards {
    ($($name:ident = $i:expr),* $(,)?) => {
        $(#[test]
        fn $name() {
            if std::env::var("CARDS_SINCE").is_ok_and(|v| !v.trim().is_empty()) {
                smoke($i);
            } else {
                mtg_engine::visibility::unchecked(|| smoke($i));
            }
        })*
    };
}

shards!(
    shard_00 = 0,
    shard_01 = 1,
    shard_02 = 2,
    shard_03 = 3,
    shard_04 = 4,
    shard_05 = 5,
    shard_06 = 6,
    shard_07 = 7,
    shard_08 = 8,
    shard_09 = 9,
    shard_10 = 10,
    shard_11 = 11,
    shard_12 = 12,
    shard_13 = 13,
    shard_14 = 14,
    shard_15 = 15,
);

/// Every filter in `v` (a card definition as JSON) with an except clause
/// (`Not(AnyOf ..)`, what `.except(..)` builds), however deep.
fn except_filters(v: &serde_json::Value, out: &mut Vec<ObjectFilter>) {
    match v {
        serde_json::Value::Object(map) => {
            if map.contains_key("zone")
                && map.contains_key("all")
                && let Ok(f) = serde_json::from_value::<ObjectFilter>(v.clone())
                && f.all.iter().any(|p| {
                    matches!(p, Predicate::Not(inner) if matches!(&**inner, Predicate::AnyOf(_)))
                })
            {
                out.push(f);
            }
            map.values().for_each(|v| except_filters(v, out));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|v| except_filters(v, out)),
        _ => {}
    }
}

/// The words after "that isn't" / "that aren't" when they name nothing but
/// a bare noun ("that isn't a permanent", "that aren't creature cards in
/// your graveyard"): the exception's own quality went unsaid.
fn bare_exception(words: &str) -> Option<&str> {
    const BARE: &[&str] = &[
        "a",
        "an",
        "or",
        "and/or",
        "in",
        "your",
        "a",
        "graveyard",
        "graveyards",
        "library",
        "libraries",
        "hand",
        "hands",
        "exile",
        "permanent",
        "permanents",
        "card",
        "cards",
        "spell",
        "spells",
        "object",
        "objects",
        "token",
        "tokens",
        "artifact",
        "artifacts",
        "creature",
        "creatures",
        "land",
        "lands",
        "enchantment",
        "enchantments",
        "planeswalker",
        "planeswalkers",
        "battle",
        "battles",
        "instant",
        "instants",
        "sorcery",
        "sorceries",
    ];
    ["that isn't ", "that aren't "].iter().find_map(|cue| {
        let rest = &words[words.find(cue)? + cue.len()..];
        rest.split_whitespace()
            .all(|w| BARE.contains(&w.trim_end_matches(',')))
            .then_some(rest)
    })
}

/// Every except clause in the card store says what it leaves out, in words
/// that name the excepted quality: never a bare noun that would read as
/// excepting everything ("creature that isn't a permanent").
#[test]
fn every_except_clause_says_what_it_leaves_out() {
    use mtg_engine::queries::describe::{describe_filter_a, describe_filter_plural};
    let mut failures = vec![];
    let mut checked = 0;
    for (id, name) in &cards::implemented() {
        let def = cards::card(id).unwrap();
        let mut filters = vec![];
        except_filters(&crate::common::definition_json(&def), &mut filters);
        for f in filters {
            checked += 1;
            for words in [describe_filter_a(&f), describe_filter_plural(&f)] {
                if std::env::var("SHOW_EXCEPT").is_ok() {
                    eprintln!("{name}: {words}");
                }
                if bare_exception(&words).is_some() {
                    failures.push(format!("{name}: {words}"));
                }
            }
        }
    }
    assert!(checked > 0, "no except clause found");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
