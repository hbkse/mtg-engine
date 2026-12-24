//! Edge of Eternities Commander (EOC) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

fn eocr_sacrifice(s: &GameState, land: ObjectId) -> GameState {
    let orb = bf(s, P0, &ZURAN_ORB);
    let i = ability_index(s, orb, "Sacrifice");
    activate(s, P0, orb, i, vec![], sacrificing(land)).unwrap()
}

/// Evendo Brushrazer: sacrificing a nontoken permanent exiles the top card,
/// playable during your turn while you've sacrificed one this turn.
#[test]
fn evendo_brushrazer_plays_what_it_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[EVENDO_BRUSHRAZER, ZURAN_ORB, FOREST, FOREST])
        .library(P0, &[MOUNTAIN, SHOCK, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = eocr_sacrifice(&s, forest);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    // {T}, Sacrifice a land: Add {R}{R}, which exiles another card.
    let razer = bf(&s, P0, &EVENDO_BRUSHRAZER);
    let land = bf(&s, P0, &MOUNTAIN);
    let i = s
        .abilities_of(razer)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, razer, i, vec![], sacrificing(land)).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let s = resolve_stack(&s);
    let shock = exiled(&s, &SHOCK);
    let target = || vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, shock, target(), Payment::from_pool()).is_ok());

    // The next turn of yours: nothing sacrificed yet.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    assert!(cast_from(&s, P0, shock, target(), Payment::from_pool()).is_err());
    let forest = bf(&s, P0, &FOREST);
    let s = eocr_sacrifice(&s, forest);
    assert!(cast_from(&s, P0, shock, target(), Payment::from_pool()).is_ok());
}

/// Evendo Brushrazer: a sacrificed token does nothing.
#[test]
fn evendo_brushrazer_ignores_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[EVENDO_BRUSHRAZER, ALTAR_OF_DEMENTIA])
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 3)
        .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldier = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let altar = bf(&s, P0, &ALTAR_OF_DEMENTIA);
    let i = ability_index(&s, altar, "Sacrifice");
    let to = vec![Target::Player(P1)];
    let s = activate(&s, P0, altar, i, to, sacrificing(soldier)).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Long-Range Sensor: a charge counter for attacking a player (once however
/// many attack), and two of them discover 4.
#[test]
fn long_range_sensor_charges_and_discovers() {
    let s = Scenario::new()
        .battlefield(P0, &[LONG_RANGE_SENSOR, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let both = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = attack(&s, P0, &both, P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let sensor = bf(&s, P0, &LONG_RANGE_SENSOR);
    assert_eq!(s.object(sensor).unwrap().counter(&charge()), 1);

    let build = |n| {
        Scenario::new()
            .battlefield(P0, &[LONG_RANGE_SENSOR])
            .counters(P0, &LONG_RANGE_SENSOR, charge(), n)
            .library(P0, &[FOREST, SERRA_ANGEL, HILL_GIANT, SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    assert!(use_ability(&build(1), P0, &LONG_RANGE_SENSOR, "Discover", vec![]).is_err());
    let s = use_ability(&build(3), P0, &LONG_RANGE_SENSOR, "Discover", vec![]).unwrap();
    let sensor = bf(&s, P0, &LONG_RANGE_SENSOR);
    assert_eq!(s.object(sensor).unwrap().counter(&charge()), 1);
    let s = resolve_top(&s);
    let giant = exiled(&s, &HILL_GIANT);
    let s = resolve_top(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Planetary Annihilation: each player keeps exactly six lands of their
/// choice, and 6 damage to each creature.
#[test]
fn planetary_annihilation_leaves_six_lands() {
    let mut mine = vec![MOUNTAIN; 7];
    mine.extend([FOREST, SERRA_ANGEL, SOL_RING]);
    let s = Scenario::new()
        .battlefield(P0, &mine)
        .battlefield(P1, &[ISLAND, ISLAND, GRIZZLY_BEARS])
        .hand(P0, &[PLANETARY_ANNIHILATION])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = play(&s, P0, &PLANETARY_ANNIHILATION, vec![]);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_land())
        .map(|o| o.id)
        .collect();
    let refused = |n: usize| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: lands[..n].to_vec(),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(5) && refused(7));
    let keep = lands[2..].to_vec();
    let s = choose(&s, P0, keep.clone());
    assert!(s.pending.is_none(), "the opponent has two");
    for id in &lands {
        assert_eq!(s.battlefield.contains(id), keep.contains(id));
    }
    assert_eq!(s.permanents().filter(|o| o.controller == P1).count(), 2);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Depthshaker Titan: the noncreature artifacts targeted are 3/3 creatures
/// with melee, trample and haste, still what they were, and sacrificed at the
/// next end step; the other one isn't.
#[test]
fn depthshaker_titan_wakes_the_artifacts() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DEPTHSHAKER_TITAN])
        .battlefield(P0, &[SOL_RING, MIND_STONE, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &DEPTHSHAKER_TITAN, vec![]);
    let [ring, stone, thopter, titan] =
        [SOL_RING, MIND_STONE, ORNITHOPTER, DEPTHSHAKER_TITAN].map(|c| bf(&s, P0, &c));
    let theirs = bf(&s, P1, &SOL_RING);
    let aim = |targets: Vec<ObjectId>| {
        let targets = targets.into_iter().map(Target::Object).collect();
        let player = P0;
        apply(
            &s,
            GameAction::ChooseTargets { player, targets },
            &ApplyFlags::NONE,
        )
    };
    assert!(aim(vec![thopter]).is_err(), "a creature");
    assert!(aim(vec![theirs]).is_err());
    assert!(aim(vec![ring, stone]).is_ok());
    let s = resolve_top(&aim(vec![ring]).unwrap());
    assert_eq!(pt(&s, ring), (3, 3));
    assert!(!s.is_creature(stone));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    for (id, has) in [(ring, true), (thopter, true), (titan, true), (bears, false)] {
        assert_eq!(s.has_keyword(id, Keyword::Haste), has);
        assert_eq!(s.has_keyword(id, Keyword::Trample), has);
    }
    let s = attack(&to_declare_attackers(&s), P0, &[ring, titan], P1);
    assert_eq!(s.stack.len(), 2, "melee for each");
    let s = resolve_stack(&s);
    assert_eq!((pt(&s, ring), pt(&s, titan)), ((4, 4), (6, 6)));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.object(stone).is_some() && s.object(titan).is_some());
}
