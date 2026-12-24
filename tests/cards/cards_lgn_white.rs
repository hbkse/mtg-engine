//! Behaviour tests for the white Legions (LGN) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Swooping Talon: having lost flying, it can be blocked by the creature it
/// provokes.
#[test]
fn swooping_talon_lands_to_provoke() {
    let s = Scenario::new()
        .battlefield(P0, &[SWOOPING_TALON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[PLAINS])
        .build();
    let s = to_declare_attackers(&s);
    let talon = s.find_on_battlefield(P0, &SWOOPING_TALON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[talon], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 1);
    assert!(try_declare_blocks(&to_declare_blockers(&s), P1, &[]).is_ok());
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let i = ability_index(&s, talon, "loses flying");
    let pay = Payment::tap(&[plains]);
    let s = resolve_top(&activate(&s, P0, talon, i, vec![], pay).unwrap());
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    block(&s, P1, bears, talon);
}

/// Beacon of Destiny: the next damage from a chosen source goes to it.
#[test]
fn beacon_of_destiny_takes_the_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEACON_OF_DESTINY])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&use_ability(&s, P0, &BEACON_OF_DESTINY, "next time", vec![]).unwrap());
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![shock])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    let beacon = bf(&s, P0, &BEACON_OF_DESTINY);
    assert_eq!(s.object(beacon).unwrap().damage, 2);
}

/// Celestial Gatekeeper: exiled as it dies, for up to two Bird and/or
/// Cleric permanent cards; it can target itself, to no use.
#[test]
fn celestial_gatekeeper_returns_birds_and_clerics() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_GATEKEEPER])
        .graveyard(P0, &[STORM_CROW, BATTLEFIELD_MEDIC, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let gatekeeper = bf(&s, P0, &CELESTIAL_GATEKEEPER);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(gatekeeper)]);
    let of =
        |s: &GameState, card: &OracleId| Target::Object(s.find_in_graveyard(P0, card).unwrap());
    let bears = GameAction::ChooseTargets {
        player: P0,
        targets: vec![of(&s, &GRIZZLY_BEARS)],
    };
    assert!(apply(&s, bears, &ApplyFlags::NONE).is_err());
    let two = vec![of(&s, &STORM_CROW), of(&s, &BATTLEFIELD_MEDIC)];
    let back = resolve_top(&choose_targets(&s, P0, two));
    assert_eq!(back.permanents_controlled_by(P0).len(), 2);
    assert_eq!(exiled_owned_by(&back, P0).len(), 1);
    let itself = vec![of(&s, &CELESTIAL_GATEKEEPER)];
    let gone = resolve_top(&choose_targets(&s, P0, itself));
    assert!(gone.permanents_controlled_by(P0).is_empty());
}

/// Deftblade Elite: its own combat damage and the damage to it, only in
/// combat.
#[test]
fn deftblade_elite_sits_out_the_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEFTBLADE_ELITE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (elite, giant) = (bf(&s, P0, &DEFTBLADE_ELITE), bf(&s, P1, &HILL_GIANT));
    let s = attack(&to_declare_attackers(&s), P1, &[giant], P0);
    let s = block(&to_declare_blockers(&s), P0, elite, giant);
    let s = Scenario::new().mana(P0, ManaType::White, 2).add_to(&s);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&use_ability(&s, P0, &DEFTBLADE_ELITE, "Prevent", vec![]).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &DEFTBLADE_ELITE).is_some());
}

/// Planar Guide: every creature leaves and comes back at the next end step,
/// each under its owner's control.
#[test]
fn planar_guide_blinks_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLANAR_GUIDE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P1, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &PLANAR_GUIDE, "Exile all", vec![]).unwrap());
    assert!(s.permanents().next().is_none());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &PLANAR_GUIDE).is_none());
}

/// Ward Sliver: every Sliver has protection from the chosen color.
#[test]
fn ward_sliver_protects_all_slivers() {
    let s = Scenario::new()
        .hand(P0, &[WARD_SLIVER])
        .battlefield(P1, &[PREDATORY_SLIVER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &WARD_SLIVER, vec![], Payment::from_pool()));
    // White, blue, black, red, green.
    let s = act(&option(&s, P0, 3), GameAction::pass(P0));
    for id in [bf(&s, P0, &WARD_SLIVER), bf(&s, P1, &PREDATORY_SLIVER)] {
        let shock = vec![Target::Object(id)];
        assert!(try_cast(&s, P1, &SHOCK, shock, Payment::from_pool()).is_err());
    }
}

/// Whipgrass Entangler: {1} for each Cleric, to attack and to block, and
/// again for each activation.
#[test]
fn whipgrass_entangler_taxes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIPGRASS_ENTANGLER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let target = vec![Target::Object(bears)];
    let entangled = use_ability(&s, P0, &WHIPGRASS_ENTANGLER, "target creature", target);
    let s = resolve_top(&entangled.unwrap());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[giant], P1));
    let forest = bf(&s, P1, &FOREST);
    let blocks = vec![BlockDeclaration {
        blocker: bears,
        attacker: giant,
    }];
    let declare = |payment: Payment| {
        let action = GameAction::declare_blockers(P1, blocks.clone()).payment(payment);
        apply(&s, action.build(), &ApplyFlags::NONE)
    };
    assert!(declare(Payment::default()).is_err());
    assert!(declare(Payment::tap(&[forest])).is_ok());
}
