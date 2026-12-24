//! Behaviour tests for the red Tempest (TMP) cards: each test puts the card
//! in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn crown_of_flames_pumps_the_enchanted_creature_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CROWN_OF_FLAMES])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CROWN_OF_FLAMES,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let crown = s.find_on_battlefield(P0, &CROWN_OF_FLAMES).unwrap();
    let i = ability_index(&s, crown, "+1/+0");
    let s = resolve_top(&activate(&s, P0, crown, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
    let i = ability_index(&s, crown, "Return this Aura");
    let s = resolve_top(&activate(&s, P0, crown, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &CROWN_OF_FLAMES).is_some());
    assert_eq!(s.power(bears), Some(3), "the pump lasts");
}

/// Rules 113.7a / 608.2h: the pump still finds the creature once the Aura
/// is back in hand.
#[test]
fn crown_of_flames_still_pumps_after_it_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CROWN_OF_FLAMES, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let crown = s.find_on_battlefield(P0, &CROWN_OF_FLAMES).unwrap();
    let pump = ability_index(&s, crown, "+1/+0");
    let back = ability_index(&s, crown, "Return this Aura");
    let s = activate(&s, P0, crown, pump, vec![], Payment::from_pool()).unwrap();
    let s = activate(&s, P0, crown, back, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_hand(P0, &CROWN_OF_FLAMES).is_some());
    assert_eq!(s.power(bears), Some(3));
}

/// Hand to Hand: during combat, no instants and no abilities but mana
/// abilities.
#[test]
fn hand_to_hand_stops_tricks_during_combat() {
    let position = |step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[HAND_TO_HAND, PRODIGAL_SORCERER, MOUNTAIN])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    for (step, allowed) in [
        (Step::PrecombatMain, true),
        (Step::BeginningOfCombat, false),
    ] {
        let s = position(step);
        let on = || vec![Target::Player(P1)];
        let tim = s.find_on_battlefield(P0, &PRODIGAL_SORCERER).unwrap();
        let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
        let shock = try_cast(&s, P0, &SHOCK, on(), Payment::from_pool());
        assert_eq!(shock.is_ok(), allowed);
        let ping = activate(&s, P0, tim, 0, on(), Payment::default());
        assert_eq!(ping.is_ok(), allowed);
        assert!(activate_for_mana(&s, P0, mountain, 0, Payment::default(), ManaType::Red).is_ok());
    }
}

/// Magmasaur: a counter each upkeep, or it's sacrificed and deals damage
/// equal to the counters it had to each player and creature without flying.
#[test]
fn magmasaur_loses_a_counter_or_erupts() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[MAGMASAUR])
        .counters(P0, &MAGMASAUR, CounterKind::PlusOnePlusOne, 4)
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 3)
        .build();
    let it = s.find_on_battlefield(P0, &MAGMASAUR).unwrap();
    let s = resolve_top(&to_upkeep_trigger(&s));
    let shrunk = option(&s, P0, 0);
    assert_eq!(shrunk.power(it), Some(3));
    assert_eq!(shrunk.player(P1).life, 20);
    let s = option(&s, P0, 1);
    assert!(s.object(it).is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// No Quarter: in a fight between creatures of different power, the weaker
/// one is destroyed before damage, whichever side it's on.
#[test]
fn no_quarter_destroys_the_weaker_creature() {
    for (attacker, blocker, dies) in [
        (HILL_GIANT, GRIZZLY_BEARS, P1),
        (GRIZZLY_BEARS, HILL_GIANT, P0),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, std::slice::from_ref(&attacker))
            .battlefield(P1, &[blocker.clone(), NO_QUARTER])
            .build();
        let a = s.find_on_battlefield(P0, &attacker).unwrap();
        let b = s.find_on_battlefield(P1, &blocker).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
        let s = resolve_stack(&block(&s, P1, b, a));
        assert_eq!(s.turn.step, Step::DeclareBlockers);
        assert_eq!(s.object(a).is_none(), dies == P0);
        assert_eq!(s.object(b).is_none(), dies == P1);
    }
}

/// Scorched Earth: X land cards discarded, X lands destroyed; X may be 0.
#[test]
fn scorched_earth_trades_land_cards_for_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SCORCHED_EARTH, FOREST, ISLAND, SHOCK])
        .battlefield(P1, &[PLAINS, SWAMP])
        .build();
    let hand = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let (forest, island, shock) = (hand(&FOREST), hand(&ISLAND), hand(&SHOCK));
    let try_with = |discards: &[ObjectId], x: u32| {
        let mut payment = Payment::from_pool();
        payment.additional = discards
            .iter()
            .map(|id| AdditionalCost::Discard(*id))
            .collect();
        let lands = s.battlefield[..x as usize].iter().copied();
        let action = GameAction::cast(P0, hand(&SCORCHED_EARTH))
            .targets(lands.map(Target::Object).collect())
            .payment(payment)
            .x(x)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(try_with(&[forest, shock], 2).is_err());
    assert!(try_with(&[forest], 2).is_err());
    assert!(try_with(&[], 0).is_ok());
    let s = resolve_top(&try_with(&[forest, island], 2).unwrap());
    assert!(s.battlefield.is_empty());
}

/// Tahngarth's Rage: +3/+0 while attacking, -2/-1 otherwise.
#[test]
fn tahngarths_rage_follows_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &TAHNGARTHS_RAGE, P0, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(2)));
    let s = attack(&s, P0, &[giant], P1);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(6), Some(3)));
}

/// Shocker: the player it damages discards their hand and draws as many.
#[test]
fn shocker_replaces_a_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHOCKER])
        .hand(P1, &[SHOCK, HILL_GIANT])
        .library(P1, &[FOREST, ISLAND, SWAMP])
        .build();
    let it = s.find_on_battlefield(P0, &SHOCKER).unwrap();
    let s = resolve_stack(&hit_unblocked(&s, it));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// Starke of Rath goes to the controller of what it destroys.
#[test]
fn starke_of_rath_changes_sides() {
    let s = Scenario::new()
        .battlefield(P0, &[STARKE_OF_RATH])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let starke = s.find_on_battlefield(P0, &STARKE_OF_RATH).unwrap();
    let on = vec![Target::Object(
        s.find_on_battlefield(P1, &HILL_GIANT).unwrap(),
    )];
    let s = resolve_top(&activate(&s, P0, starke, 0, on, Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.object(starke).unwrap().controller, P1);
}

/// Mogg Conscripts attacks only after you've cast a creature spell this
/// turn; another spell isn't enough.
#[test]
fn mogg_conscripts_needs_a_creature_spell() {
    for (spell, target, can) in [
        (SHOCK, vec![Target::Player(P1)], false),
        (HILL_GIANT, vec![], true),
    ] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[MOGG_CONSCRIPTS])
            .hand(P0, std::slice::from_ref(&spell))
            .build();
        let it = s.find_on_battlefield(P0, &MOGG_CONSCRIPTS).unwrap();
        let s = resolve_top(&cast(&s, P0, &spell, target, Payment::from_pool()));
        let s = to_declare_attackers(&s);
        assert_eq!(try_declare_attack(&s, P0, &[it], P1).is_ok(), can);
    }
}

/// Kindle: 2 plus the Kindles in all graveyards, not itself.
#[test]
fn kindle_counts_the_kindles_in_all_graveyards() {
    let s = Scenario::new()
        .hand(P0, &[KINDLE])
        .mana(P0, ManaType::Red, 2)
        .graveyard(P0, &[KINDLE, SHOCK])
        .graveyard(P1, &[KINDLE])
        .build();
    let on = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &KINDLE, on, Payment::from_pool()));
    assert_eq!(s.player(P1).life, 16);
}
