//! Behaviour tests for the blue Commander Masters (CMM) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counters[&CounterKind::Loyalty]
}

/// Sparkshaper Visionary: "choose any number of target planeswalkers you
/// control. Until end of turn, they become 3/3 blue Bird creatures with
/// flying, hexproof, and 'Whenever this creature deals combat damage to a
/// player, scry 1.' (They're no longer planeswalkers. Loyalty abilities can
/// still be activated.)"
#[test]
fn sparkshaper_visionary_turns_planeswalkers_into_birds() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SPARKSHAPER_VISIONARY,
                CHANDRA_NOVICE_PYROMANCER,
                JACE_BELEREN,
            ],
        )
        .battlefield(P1, &[JACE_BELEREN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (chandra, jace) = (
        bf(&s, P0, &CHANDRA_NOVICE_PYROMANCER),
        bf(&s, P0, &JACE_BELEREN),
    );
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &JACE_BELEREN))],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(chandra)]));
    let c = s.characteristics(chandra).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert_eq!(c.subtypes, vec!["Bird".to_string()]);
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(pt(&s, chandra), (3, 3));
    assert!(s.has_keyword(chandra, Keyword::Flying));
    assert!(s.has_keyword(chandra, Keyword::Hexproof));
    // Not chosen: still a planeswalker.
    assert!(!s.is_creature(jace));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[chandra], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 17);
    let s = keep_all(&resolve_top(&s));
    // Its loyalty abilities still work.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let before = loyalty(&s, chandra);
    let up = resolve_top(&use_ability(&s, P0, &CHANDRA_NOVICE_PYROMANCER, "+1", vec![]).unwrap());
    assert_eq!(loyalty(&up, chandra), before + 1);
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let c = s.characteristics(chandra).unwrap();
    assert_eq!(c.types, vec![CardType::Planeswalker]);
}

fn titan(trigger: impl Fn(GameState) -> GameState) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ELVISH_MYSTIC, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .battlefield(P1, &[ELVISH_MYSTIC])
        .hand(P0, &[TITAN_OF_LITTJARA, MURDER])
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .build();
    let s = play(&s, P0, &TITAN_OF_LITTJARA, vec![]);
    let s = name(&s, P0, "Elf");
    let id = bf(&s, P0, &TITAN_OF_LITTJARA);
    let c = s.characteristics(id).unwrap();
    assert!(c.has_subtype("Elf") && c.has_subtype("Illusion"));
    trigger(s)
}

/// Titan of Littjara: "you may draw a card for each other creature you
/// control that shares a creature type with it. If you do, discard a card."
#[test]
fn titan_of_littjara_draws_for_each_sharing_creature_then_discards() {
    let s = titan(|s| resolve_top(&s));
    // Murder, then two cards (the two Elves), then a discard.
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 3);
    let forest = yes.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&yes, P0, vec![forest]);
    assert_eq!(yes.player(P0).hand.len(), 2);
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 1);
    assert!(no.pending.is_none());
}

/// Titan of Littjara: gone by then, it's judged as it last existed (rule
/// 608.2h).
#[test]
fn titan_of_littjara_killed_in_response_still_counts() {
    let s = titan(|s| {
        let id = bf(&s, P0, &TITAN_OF_LITTJARA);
        resolve_top(&play(&s, P0, &MURDER, vec![obj(id)]))
    });
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.pending.is_some(), "a discard");
}

/// Titan of Littjara: with nothing to draw for, nothing is discarded; it
/// triggers as it attacks too.
#[test]
fn titan_of_littjara_attacking_alone_draws_and_discards_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TITAN_OF_LITTJARA, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .build();
    let id = bf(&s, P0, &TITAN_OF_LITTJARA);
    let s = attack(&s, P0, &[id], P1);
    assert_eq!(s.stack.len(), 1);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = option(&s, P0, 1);
    }
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Vronos, +1: "Up to two other target planeswalkers you control phase out
/// at the beginning of the next end step."
#[test]
fn vronos_phases_out_two_other_planeswalkers_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VRONOS_MASKED_INQUISITOR,
                JACE_BELEREN,
                CHANDRA_NOVICE_PYROMANCER,
            ],
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let vronos = bf(&s, P0, &VRONOS_MASKED_INQUISITOR);
    let jace = bf(&s, P0, &JACE_BELEREN);
    let chandra = bf(&s, P0, &CHANDRA_NOVICE_PYROMANCER);
    let plus = |targets| use_ability(&s, P0, &VRONOS_MASKED_INQUISITOR, "+1", targets);
    assert!(plus(vec![obj(vronos)]).is_err());
    assert!(plus(vec![]).is_ok());
    let s = resolve_top(&plus(vec![obj(jace), obj(chandra)]).unwrap());
    assert!(s.find_on_battlefield(P0, &JACE_BELEREN).is_some());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &JACE_BELEREN).is_none());
    assert!(
        s.find_on_battlefield(P0, &CHANDRA_NOVICE_PYROMANCER)
            .is_none()
    );
    // They phase in as their controller's next turn begins, the same
    // objects.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(bf(&s, P0, &JACE_BELEREN), jace);
    assert_eq!(loyalty(&s, jace), 3);
}

/// Vronos, −2: "return up to one target nonland permanent that player
/// controls to its owner's hand."
#[test]
fn vronos_returns_an_opponents_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[VRONOS_MASKED_INQUISITOR, GRIZZLY_BEARS])
        .battlefield(P1, &[CRAW_WURM, MEMNITE, FOREST])
        .build();
    let minus = |targets| use_ability(&s, P0, &VRONOS_MASKED_INQUISITOR, "−2", targets);
    let (wurm, memnite) = (bf(&s, P1, &CRAW_WURM), bf(&s, P1, &MEMNITE));
    assert!(minus(vec![obj(bf(&s, P1, &FOREST))]).is_err());
    assert!(minus(vec![obj(bf(&s, P0, &GRIZZLY_BEARS))]).is_err());
    assert!(minus(vec![obj(wurm), obj(memnite)]).is_err());
    let s = resolve_top(&minus(vec![obj(wurm)]).unwrap());
    assert!(s.find_in_hand(P1, &CRAW_WURM).is_some());
}

/// Vronos, −7: "Target artifact you control becomes a 9/9 Construct
/// artifact creature and gains vigilance, indestructible, and 'This
/// creature can't be blocked.'" Rulings: it loses its other creature types
/// and keeps its abilities; it has no duration.
#[test]
fn vronos_makes_an_unblockable_construct_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[VRONOS_MASKED_INQUISITOR, ORNITHOPTER])
        .counters(P0, &VRONOS_MASKED_INQUISITOR, CounterKind::Loyalty, 2)
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let minus = |targets| use_ability(&s, P0, &VRONOS_MASKED_INQUISITOR, "−7", targets);
    assert!(minus(vec![obj(bf(&s, P1, &SOL_RING))]).is_err());
    let s = resolve_top(&minus(vec![obj(thopter)]).unwrap());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert_eq!(pt(&s, thopter), (9, 9));
    let c = s.characteristics(thopter).unwrap();
    assert_eq!(c.subtypes, vec!["Construct".to_string()]);
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    for k in [Keyword::Flying, Keyword::Vigilance, Keyword::Indestructible] {
        assert!(s.has_keyword(thopter, k));
    }
    assert!(s.cant_be_blocked(thopter));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[thopter], P1);
    assert!(!s.object(thopter).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 11);
}

/// Taunting Sliver: itself and each other Sliver you control goads a
/// creature an opponent controls as it enters.
#[test]
fn taunting_sliver_goads_for_each_sliver_that_enters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[TAUNTING_SLIVER, PLATED_SLIVER, GRIZZLY_BEARS])
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let enter = |s: &GameState, card: &OracleId| {
        resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
    };
    let s = enter(&s, &TAUNTING_SLIVER);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(s.goaders(bears), vec![P0]);
    assert!(s.goaders(giant).is_empty());
    let s = enter(&s, &PLATED_SLIVER);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(s.goaders(giant), vec![P0]);
    let s = enter(&s, &GRIZZLY_BEARS);
    assert!(s.stack.is_empty() && s.pending.is_none(), "not a Sliver");
}
