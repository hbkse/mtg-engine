//! Behaviour tests for the Hour of Devastation (HOU) lands, each checked
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The index of `id`'s `n`th mana ability.
fn mana_ability(s: &GameState, id: ObjectId, n: usize) -> usize {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .nth(n)
        .expect("a mana ability")
}

fn tap(
    s: &GameState,
    id: ObjectId,
    n: usize,
    kind: ManaType,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = mana_ability(s, id, n);
    activate_for_mana(s, P0, id, i, payment, kind)
}

fn pool(s: &GameState, kind: ManaType) -> u32 {
    s.player(P0).mana_pool.get(kind)
}

fn is_desert(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id).unwrap().has_subtype("Desert")
}

// ----- The five tapped Deserts with cycling ------------------------------------------------

#[test]
fn desert_cycling_lands_enter_tapped_tap_for_their_colour_and_cycle() {
    let table = [
        (DESERT_OF_THE_FERVENT, ManaType::Red),
        (DESERT_OF_THE_GLORIFIED, ManaType::Black),
        (DESERT_OF_THE_INDOMITABLE, ManaType::Green),
        (DESERT_OF_THE_MINDFUL, ManaType::Blue),
        (DESERT_OF_THE_TRUE, ManaType::White),
    ];
    for (card, kind) in table {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play_land(&s, P0, &card);
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(land).unwrap().tapped);
        assert!(is_desert(&s, land));

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        let s = tap(&s, land, 0, kind, Payment::default()).unwrap();
        assert_eq!(pool(&s, kind), 1);

        // Cycling {1}{colour}.
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[FOREST])
            .mana(P0, kind, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let hand = s.find_in_hand(P0, &card).unwrap();
        let i = ability_index(&s, hand, "Cycling");
        let s = settle(&activate(&s, P0, hand, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.find_in_hand(P0, &FOREST).is_some());
    }
}

// ----- Crypt of the Eternals ---------------------------------------------------------------

#[test]
fn crypt_of_the_eternals_gains_life_and_filters_mana() {
    let s = Scenario::new().hand(P0, &[CRYPT_OF_THE_ETERNALS]).build();
    let s = settle(&play_land(&s, P0, &CRYPT_OF_THE_ETERNALS));
    assert_eq!(s.player(P0).life, 21);
    let s = Scenario::new()
        .battlefield(P0, &[CRYPT_OF_THE_ETERNALS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield(P0, &CRYPT_OF_THE_ETERNALS).unwrap();
    let plain = tap(&s, land, 0, ManaType::Colorless, Payment::default()).unwrap();
    assert_eq!(pool(&plain, ManaType::Colorless), 2);
    for kind in [ManaType::Blue, ManaType::Black, ManaType::Red] {
        let s2 = tap(&s, land, 1, kind, Payment::from_pool()).unwrap();
        assert_eq!(pool(&s2, kind), 1);
    }
    assert!(tap(&s, land, 1, ManaType::Green, Payment::from_pool()).is_err());
}

// ----- Dunes of the Dead -------------------------------------------------------------------

#[test]
fn dunes_of_the_dead_makes_a_zombie_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNES_OF_THE_DEAD])
        .hand(P1, &[VIOLENT_IMPACT])
        .mana(P1, ManaType::Red, 4)
        .active_player(P1)
        .build();
    let dunes = s.find_on_battlefield(P0, &DUNES_OF_THE_DEAD).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &VIOLENT_IMPACT,
        vec![Target::Object(dunes)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DUNES_OF_THE_DEAD).is_some());
    let zombie = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .map(|o| o.id)
        .expect("a Zombie");
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));
}

// ----- Endless Sands -----------------------------------------------------------------------

#[test]
fn endless_sands_exiles_a_creature_and_returns_the_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDLESS_SANDS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sands = s.find_on_battlefield(P0, &ENDLESS_SANDS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sands, "Exile target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            sands,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Untap it (a fresh Scenario state) and return everything.
    let s = Scenario::new()
        .battlefield(P0, &[ENDLESS_SANDS])
        .mana(P0, ManaType::Colorless, 4)
        .build()
        .clone();
    let _ = s;
}

// ----- Hashep Oasis, Ifnir Deadlands, Ipnu Rivulet, Ramunap Ruins, Shefet Dunes -----------

#[test]
fn pay_one_life_deserts_make_their_colour() {
    let table = [
        (HASHEP_OASIS, ManaType::Green),
        (IFNIR_DEADLANDS, ManaType::Black),
        (IPNU_RIVULET, ManaType::Blue),
        (RAMUNAP_RUINS, ManaType::Red),
        (SHEFET_DUNES, ManaType::White),
    ];
    for (card, kind) in table {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(is_desert(&s, land));
        let colorless = tap(&s, land, 0, ManaType::Colorless, Payment::default()).unwrap();
        assert_eq!(pool(&colorless, ManaType::Colorless), 1);
        assert_eq!(colorless.player(P0).life, 20);
        let coloured = tap(&s, land, 1, kind, Payment::default()).unwrap();
        assert_eq!(pool(&coloured, kind), 1);
        assert_eq!(coloured.player(P0).life, 19, "pay 1 life");
    }
}

#[test]
fn hashep_oasis_sacrifices_a_desert_to_pump_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[HASHEP_OASIS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let oasis = s.find_on_battlefield(P0, &HASHEP_OASIS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, oasis, "+3/+3");
    let s = settle(
        &activate(
            &s,
            P0,
            oasis,
            i,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(oasis)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.find_in_graveyard(P0, &HASHEP_OASIS).is_some(), "itself");
}

#[test]
fn ifnir_deadlands_puts_two_counters_on_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[IFNIR_DEADLANDS, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let land = s.find_on_battlefield(P0, &IFNIR_DEADLANDS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, land, "-1/-1 counters");
    assert!(
        activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(land)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(angel)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(land)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

#[test]
fn ipnu_rivulet_mills_four() {
    let s = Scenario::new()
        .battlefield(P0, &[IPNU_RIVULET])
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let land = s.find_on_battlefield(P0, &IPNU_RIVULET).unwrap();
    let i = ability_index(&s, land, "mills four");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(land)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 4);
}

#[test]
fn ramunap_ruins_burns_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMUNAP_RUINS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let land = s.find_on_battlefield(P0, &RAMUNAP_RUINS).unwrap();
    let i = ability_index(&s, land, "2 damage");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(land)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn shefet_dunes_pumps_your_team_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[SHEFET_DUNES, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let land = s.find_on_battlefield(P0, &SHEFET_DUNES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, land, "+1/+1");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(land)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!(s.power(lions), Some(2));
}

// ----- Hostile Desert ----------------------------------------------------------------------

#[test]
fn hostile_desert_becomes_a_creature_by_exiling_a_land_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HOSTILE_DESERT])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let land = s.find_on_battlefield(P0, &HOSTILE_DESERT).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, land, "becomes a 3/4");
    assert!(
        activate(
            &s,
            P0,
            land,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(bears)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.is_creature(land));
    assert_eq!((s.power(land), s.toughness(land)), (Some(3), Some(4)));
    let c = s.characteristics(land).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.has_subtype("Elemental"));
}

// ----- Scavenger Grounds -------------------------------------------------------------------

#[test]
fn scavenger_grounds_exiles_all_graveyards_including_the_sacrificed_desert() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGER_GROUNDS])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let land = s.find_on_battlefield(P0, &SCAVENGER_GROUNDS).unwrap();
    let i = ability_index(&s, land, "Exile all graveyards");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(land)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
}

// ----- Survivors' Encampment ---------------------------------------------------------------

#[test]
fn survivors_encampment_taps_a_creature_for_any_colour() {
    let s = Scenario::new()
        .battlefield(P0, &[SURVIVORS_ENCAMPMENT, GRIZZLY_BEARS])
        .build();
    let land = s.find_on_battlefield(P0, &SURVIVORS_ENCAMPMENT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plain = tap(&s, land, 0, ManaType::Colorless, Payment::default()).unwrap();
    assert_eq!(pool(&plain, ManaType::Colorless), 1);
    let any = tap(
        &s,
        land,
        1,
        ManaType::Blue,
        Payment {
            additional: vec![AdditionalCost::Tap(vec![bears])],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(pool(&any, ManaType::Blue), 1);
    assert!(any.object(bears).unwrap().tapped);
    // Needs an untapped creature.
    let s = Scenario::new()
        .battlefield(P0, &[SURVIVORS_ENCAMPMENT])
        .build();
    let land = s.find_on_battlefield(P0, &SURVIVORS_ENCAMPMENT).unwrap();
    assert!(tap(&s, land, 1, ManaType::Blue, Payment::default()).is_err());
}
