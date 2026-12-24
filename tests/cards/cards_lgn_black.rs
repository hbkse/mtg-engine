//! Behaviour tests for the black Legions (LGN) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Embalmed Brawler: attacking or blocking costs you 1 life for each
/// +1/+1 counter on it as the ability resolves.
#[test]
fn embalmed_brawler_costs_life_for_its_counters() {
    let scenario = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[EMBALMED_BRAWLER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &EMBALMED_BRAWLER, CounterKind::PlusOnePlusOne, 2)
    };
    let s = scenario().build();
    let id = s.find_on_battlefield(P0, &EMBALMED_BRAWLER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[id], P1));
    assert_eq!(s.player(P0).life, 18);
    let s = scenario().active_player(P1).build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    let s = resolve_top(&block(&s, P0, id, bears));
    assert_eq!(s.player(P0).life, 18);
}

/// Bane of the Living: X is what was paid for its morph cost.
#[test]
fn bane_of_the_living_shrinks_by_its_morph_x() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BANE_OF_THE_LIVING])
        .mana(P0, ManaType::Black, 7)
        .build();
    let (s, bane) = play_face_down(&s, P0, &BANE_OF_THE_LIVING);
    let s = resolve_stack(&turn_face_up(&s, P0, bane, 2));
    assert_eq!(pt(&s, bane), (2, 1));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (1, 1));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Corpse Harvester: a Zombie card and a Swamp card, either or both.
#[test]
fn corpse_harvester_finds_a_zombie_and_a_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[CORPSE_HARVESTER, GRIZZLY_BEARS])
        .library(P0, &[SCATHE_ZOMBIES, SWAMP, SCATHE_ZOMBIES])
        .mana(P0, ManaType::Black, 2)
        .build();
    let (harvester, bears) = (bf(&s, P0, &CORPSE_HARVESTER), bf(&s, P0, &GRIZZLY_BEARS));
    let i = ability_index(&s, harvester, "Search");
    let s = resolve_top(&activate(&s, P0, harvester, i, vec![], sacrificing(bears)).unwrap());
    let zombies: Vec<_> = s.player(P0).library.clone();
    let pick = |ids: Vec<ObjectId>| GameAction::ChooseObjects {
        player: P0,
        objects: ids,
    };
    let two_zombies = pick(vec![zombies[0], zombies[2]]);
    assert!(apply(&s, two_zombies, &ApplyFlags::NONE).is_err());
    let s = act(&s, pick(vec![zombies[0], zombies[1]]));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Dark Supplicant fetches Scion of Darkness from any of three zones.
#[test]
fn dark_supplicant_calls_the_scion() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_SUPPLICANT, BATTLEFIELD_MEDIC, BATTLEFIELD_MEDIC])
        .graveyard(P0, &[SCION_OF_DARKNESS])
        .unknown_library(P0, 2)
        .build();
    let clerics = s.permanents_controlled_by(P0);
    let supplicant = bf(&s, P0, &DARK_SUPPLICANT);
    let i = ability_index(&s, supplicant, "Scion");
    let payment = Payment {
        additional: clerics.into_iter().map(AdditionalCost::Sacrifice).collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, supplicant, i, vec![], payment).unwrap());
    let s = option(&s, P0, 0);
    let scion = s.find_in_graveyard(P0, &SCION_OF_DARKNESS).unwrap();
    let s = choose(&s, P0, vec![scion]);
    assert!(s.find_on_battlefield(P0, &SCION_OF_DARKNESS).is_some());
}

/// Hollow Specter: X paid, X cards revealed, one of them chosen.
#[test]
fn hollow_specter_buys_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[HOLLOW_SPECTER, SWAMP, SWAMP])
        .hand(P1, &[SHOCK, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let specter = bf(&s, P0, &HOLLOW_SPECTER);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = attack(&to_declare_attackers(&s), P0, &[specter], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = pay(&resolve_top(&s), P0, Some(Payment::tap(&swamps)));
    let shown = [&SHOCK, &GRIZZLY_BEARS].map(|c| s.find_in_hand(P1, c).unwrap());
    let s = choose(&s, P1, shown.to_vec());
    let giant = GameAction::ChooseObjects {
        player: P0,
        objects: vec![s.find_in_hand(P1, &HILL_GIANT).unwrap()],
    };
    assert!(apply(&s, giant, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![shown[1]]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Scion of Darkness: a creature card of the damaged player's graveyard,
/// under your control.
#[test]
fn scion_of_darkness_steals_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_DARKNESS])
        .graveyard(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let scion = bf(&s, P0, &SCION_OF_DARKNESS);
    let s = attack(&to_declare_attackers(&s), P0, &[scion], P1);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && s.turn.step == Step::CombatDamage
    });
    let giant = Target::Object(s.find_in_graveyard(P1, &HILL_GIANT).unwrap());
    let bears = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(
            s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
        )],
    };
    assert!(apply(&s, bears, &ApplyFlags::NONE).is_err());
    let s = option(&resolve_top(&choose_targets(&s, P0, vec![giant])), P0, 1);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}
