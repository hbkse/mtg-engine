//! Behaviour tests for the blue Torment (TOR) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Aquamoeba: each activation switches again.
#[test]
fn aquamoeba_switches_and_switches_back() {
    let s = Scenario::new()
        .battlefield(P0, &[AQUAMOEBA])
        .hand(P0, &[SHOCK, OPT])
        .build();
    let it = s.find_on_battlefield(P0, &AQUAMOEBA).unwrap();
    let go = |s: &GameState| {
        let paid = Payment {
            additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
            ..Payment::default()
        };
        resolve_top(&activate(s, P0, it, 0, vec![], paid).unwrap())
    };
    let s = go(&s);
    assert_eq!((s.power(it), s.toughness(it)), (Some(3), Some(1)));
    let s = go(&s);
    assert_eq!((s.power(it), s.toughness(it)), (Some(1), Some(3)));
}

/// Breakthrough: four cards, and only X are kept.
#[test]
fn breakthrough_keeps_x_cards() {
    let s = Scenario::new()
        .hand(P0, &[BREAKTHROUGH, SHOCK, OPT])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_x(&s, P0, &BREAKTHROUGH, vec![], 1, Payment::from_pool());
    let s = choose(&resolve_top(&s), P0, vec![shock]);
    assert_eq!(s.player(P0).hand, vec![shock]);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Cephalid Snitch: black can target the creature again; other protection
/// stays.
#[test]
fn cephalid_snitch_takes_protection_from_black_away() {
    let s = Scenario::new()
        .battlefield(P0, &[CEPHALID_SNITCH])
        .battlefield(P1, &[MYSTIC_CRUSADER])
        .hand(P0, &[MURDER, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let snitch = s.find_on_battlefield(P0, &CEPHALID_SNITCH).unwrap();
    let it = obj(s.find_on_battlefield(P1, &MYSTIC_CRUSADER).unwrap());
    let can =
        |s: &GameState, c: &OracleId| try_cast(s, P0, c, vec![it], Payment::from_pool()).is_ok();
    assert!(!can(&s, &MURDER) && !can(&s, &SHOCK));
    let s = resolve_top(&activate(&s, P0, snitch, 0, vec![it], Payment::default()).unwrap());
    assert!(can(&s, &MURDER) && !can(&s, &SHOCK));
}

/// Cephalid Vandal: a counter more, and as many cards, each upkeep.
#[test]
fn cephalid_vandal_mills_more_each_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CEPHALID_VANDAL])
        .counters(P0, &CEPHALID_VANDAL, CounterKind::Named("shred".into()), 2)
        .unknown_library(P0, 6)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(resolve_top(&s).player(P0).graveyard.len(), 3);
}

/// Coral Net can't go on a red creature; its creature's controller discards
/// or loses it.
#[test]
fn coral_net_asks_the_creatures_controller() {
    let s = Scenario::new()
        .hand(P0, &[CORAL_NET])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .unknown_library(P1, 4)
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let pool = Payment::from_pool();
    assert!(try_cast(&s, P0, &CORAL_NET, vec![obj(giant)], pool.clone()).is_err());
    let s = resolve_top(&cast(&s, P0, &CORAL_NET, vec![obj(bears)], pool));
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let kept = choose(&s, P1, vec![shock]);
    assert!(kept.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let gone = choose(&s, P1, vec![]);
    assert!(gone.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Hydromorph Guardian: only a spell that targets your creature.
#[test]
fn hydromorph_guardian_protects_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HYDROMORPH_GUARDIAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let it = s.find_on_battlefield(P0, &HYDROMORPH_GUARDIAN).unwrap();
    let go = |t: ObjectId| {
        let s = cast(&s, P0, &SHOCK, vec![obj(t)], Payment::from_pool());
        let shock = spell_at(&s, 0);
        activate(&s, P0, it, 0, vec![obj(shock)], Payment::from_pool())
    };
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let yours = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(go(theirs).is_err());
    assert_eq!(resolve_top(&go(yours).unwrap()).stack.len(), 0);
}

/// Llawan: blue creatures home, and none cast.
#[test]
fn llawan_shuts_blue_creatures_out() {
    let s = Scenario::new()
        .hand(P0, &[LLAWAN_CEPHALID_EMPRESS])
        .battlefield(P1, &[WIND_DRAKE, HILL_GIANT])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &LLAWAN_CEPHALID_EMPRESS,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P1, &WIND_DRAKE).is_some());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = Scenario::new().mana(P1, ManaType::Blue, 3).add_to(&s);
    assert!(try_cast(&s, P1, &WIND_DRAKE, vec![], Payment::from_pool()).is_err());
}

/// Retraced Image: only a card named like a permanent comes in.
#[test]
fn retraced_image_matches_a_permanents_name() {
    let s = Scenario::new()
        .hand(P0, &[RETRACED_IMAGE, HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &RETRACED_IMAGE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(
        choose(&s, P0, vec![giant])
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_some()
    );
    assert!(
        choose(&s, P0, vec![bears])
            .find_in_hand(P0, &GRIZZLY_BEARS)
            .is_some()
    );
}
