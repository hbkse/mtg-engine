//! The Lord of the Rings Commander (LTC) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's tokens of that name (rule 111.4: "Food Token").
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == format!("{name} Token"))
        .collect()
}

/// A free creature spell with these types.
fn free_creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        types,
        power,
        toughness,
    )
}

/// Corsairs of Umbar: "Target Goblin, Orc, or Pirate can't be blocked this
/// turn"; combat damage to a player amasses Orcs 3.
#[test]
fn corsairs_of_umbar_slips_past_and_amasses() {
    let s = Scenario::new()
        .battlefield(P0, &[CORSAIRS_OF_UMBAR, BEAR_CUB])
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, free_creature("Orc", &["Orc"], 1, 1))
        .build();
    let corsairs = bf(&s, P0, &CORSAIRS_OF_UMBAR);
    let i = ability_index(&s, corsairs, "can't be blocked");
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let go = |target: ObjectId| {
        activate(
            &s,
            P0,
            corsairs,
            i,
            vec![obj(target)],
            Payment::tap(&islands),
        )
    };
    assert!(go(bf(&s, P0, &BEAR_CUB)).is_err());
    let orc = bf(&s, P0, &OracleId::new("test-Orc"));
    let orcs = settle(&go(orc).unwrap());
    assert!(orcs.cant_be_blocked(orc) && !orcs.cant_be_blocked(corsairs));
    let s2 = settle(&go(corsairs).unwrap());
    assert!(s2.cant_be_blocked(corsairs));
    let s2 = settle(&hit_unblocked(&s2, corsairs));
    assert_eq!(s2.player(P1).life, 17);
    let army = tokens(&s2, P0, "Orc Army")[0];
    assert_eq!((pt(&s2, army), plus_ones(&s2, army)), ((3, 3), 3));
}

/// Corsairs of Umbar's amass ruling: with an Army already, the counters go
/// on it, and it becomes an Orc in addition to its other types.
#[test]
fn corsairs_of_umbar_amasses_onto_another_army() {
    let s = Scenario::new()
        .battlefield(P0, &[CORSAIRS_OF_UMBAR])
        .permanent(P0, free_creature("Horde", &["Zombie", "Army"], 1, 1))
        .build();
    let corsairs = bf(&s, P0, &CORSAIRS_OF_UMBAR);
    let army = bf(&s, P0, &OracleId::new("test-Horde"));
    let s = settle(&hit_unblocked(&s, corsairs));
    assert!(tokens(&s, P0, "Orc Army").is_empty());
    assert_eq!(pt(&s, army), (4, 4));
    let now = s.characteristics(army).unwrap();
    assert!(now.has_subtype("Orc") && now.has_subtype("Zombie") && now.has_subtype("Army"));
}

/// Monstrosity of the Lake: paying {5} taps all of the opponents' creatures
/// and stuns each of them, one already tapped included; not paying does
/// nothing.
#[test]
fn monstrosity_of_the_lake_taps_and_stuns_for_five() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MONSTROSITY_OF_THE_LAKE])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MONSTROSITY_OF_THE_LAKE,
        vec![],
        Payment::from_pool(),
    ));
    let (bears, cub) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &BEAR_CUB));
    let stunned = |s: &GameState, id: ObjectId| {
        s.object(id)
            .unwrap()
            .counter(&CounterKind::Named("stun".into()))
    };
    let no = settle(&pay(&s, P0, None));
    assert!(!no.object(bears).unwrap().tapped);
    assert_eq!(stunned(&no, cub), 0);
    let yes = settle(&pay(&s, P0, Some(Payment::from_pool())));
    assert!(yes.object(bears).unwrap().tapped);
    assert_eq!((stunned(&yes, bears), stunned(&yes, cub)), (1, 1));
    let lions = bf(&yes, P0, &SAVANNAH_LIONS);
    assert_eq!(
        (yes.object(lions).unwrap().tapped, stunned(&yes, lions)),
        (false, 0)
    );
}

/// Monstrosity of the Lake's islandcycling finds an Island card, not another
/// land.
#[test]
fn monstrosity_of_the_lake_islandcycles() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MONSTROSITY_OF_THE_LAKE])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let card = s.find_in_hand(P0, &MONSTROSITY_OF_THE_LAKE).unwrap();
    let i = s
        .abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![forest],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = settle(&choose(&s, P0, vec![island]));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &MONSTROSITY_OF_THE_LAKE).is_some());
}

/// Raise the Palisade: "Return all creatures that aren't of the chosen type
/// to their owners' hands."
#[test]
fn raise_the_palisade_returns_all_but_the_chosen_type() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RAISE_THE_PALISADE])
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES, DARKSTEEL_INGOT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, WOODLAND_CHANGELING])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RAISE_THE_PALISADE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&name(&s, P0, "Bear"));
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    for (p, stays) in [
        (P0, BEAR_CUB),
        (P0, DARKSTEEL_INGOT),
        (P1, GRIZZLY_BEARS),
        (P1, WOODLAND_CHANGELING),
    ] {
        assert!(s.find_on_battlefield(p, &stays).is_some(), "{stays}");
    }
}
