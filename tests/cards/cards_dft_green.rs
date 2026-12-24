//! Behaviour tests for the green Aetherdrift (DFT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn cast0(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Power and toughness from the characteristics (a noncreature Vehicle
/// has them too, 301.7a).
fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    let c = s.characteristics(id).unwrap();
    (c.power, c.toughness)
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// Agonasaur Rex: cycling {2}{G}; when cycled, two +1/+1 counters on up to
/// one target creature or Vehicle, which gains trample and indestructible.
/// A noncreature Vehicle is a legal target; with no target nothing happens.
#[test]
fn agonasaur_rex_cycling_buffs_a_creature_or_vehicle() {
    let position = || {
        Scenario::new()
            .hand(P0, &[AGONASAUR_REX])
            .battlefield(P0, &[BEAR_CUB, GREAT_GILDED_BOAT])
            .mana(P0, ManaType::Green, 3)
            .library(P0, &[FOREST])
            .build()
    };
    for card in [BEAR_CUB, GREAT_GILDED_BOAT] {
        let s = position();
        let target = bf(&s, P0, &card);
        let rex = s.find_in_hand(P0, &AGONASAUR_REX).unwrap();
        let i = ability_index(&s, rex, "cycling");
        let s = activate(&s, P0, rex, i, vec![], Payment::from_pool()).unwrap();
        let s = trigger_targets(&s, vec![obj(target)]);
        let s = settle(&s);
        assert!(s.find_in_graveyard(P0, &AGONASAUR_REX).is_some());
        assert!(s.find_in_hand(P0, &FOREST).is_some());
        assert_eq!(counters(&s, target), 2);
        assert!(s.has_keyword(target, Keyword::Trample));
        assert!(s.has_keyword(target, Keyword::Indestructible));
    }
    // Up to one: no target, no counters.
    let s = position();
    let rex = s.find_in_hand(P0, &AGONASAUR_REX).unwrap();
    let i = ability_index(&s, rex, "cycling");
    let s = activate(&s, P0, rex, i, vec![], Payment::from_pool()).unwrap();
    let s = trigger_targets(&s, vec![]);
    let s = settle(&s);
    assert_eq!(counters(&s, bf(&s, P0, &BEAR_CUB)), 0);
    // An opponent's land is not a legal target (not a creature or Vehicle).
    let s = Scenario::new()
        .hand(P0, &[AGONASAUR_REX])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .library(P0, &[FOREST])
        .build();
    let rex = s.find_in_hand(P0, &AGONASAUR_REX).unwrap();
    let i = ability_index(&s, rex, "cycling");
    let s = activate(&s, P0, rex, i, vec![], Payment::from_pool()).unwrap();
    let land = bf(&s, P1, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(land)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Beastrider Vanguard: {4}{G}: look at the top three, you may put a
/// permanent card from among them into your hand; the rest go on the bottom.
#[test]
fn beastrider_vanguard_takes_a_permanent_from_the_top_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEASTRIDER_VANGUARD])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 5)
        .build();
    let v = bf(&s, P0, &BEASTRIDER_VANGUARD);
    let i = ability_index(&s, v, "Look at the top three");
    let s = resolve_top(&activate(&s, P0, v, i, vec![], Payment::from_pool()).unwrap());
    let library = s.player(P0).library.clone();
    let bolt = library[0];
    let bear = library[1];
    // The Bolt is not a permanent card: it can't be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bear]);
    // The rest (Bolt, Forest) go to the bottom in any order.
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![library[0], library[2]])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.oracle_id,
        Some(MOUNTAIN)
    );
}

/// Bestow Greatness: +4/+4 and trample until end of turn on a creature.
#[test]
fn bestow_greatness_pumps_and_grants_trample() {
    let s = Scenario::new()
        .hand(P0, &[BESTOW_GREATNESS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &BESTOW_GREATNESS, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(6), Some(6)));
    assert!(s.has_keyword(bear, Keyword::Trample));
    // A Vehicle that isn't a creature is not a legal target.
    let s = Scenario::new()
        .hand(P0, &[BESTOW_GREATNESS])
        .battlefield(P0, &[GREAT_GILDED_BOAT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    assert!(
        try_cast(
            &s,
            P0,
            &BESTOW_GREATNESS,
            vec![obj(boat)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Taps `crew` to pay a crew cost.
fn crew_payment(crew: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(crew.to_vec())],
        ..Payment::from_pool()
    }
}

/// Crews `vehicle` with `crew` and runs the game to the declare attackers
/// decision (from the precombat main phase).
fn crew_and_reach_attackers(s: &GameState, vehicle: ObjectId, crew: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    let s = resolve_top(&activate(s, P0, vehicle, i, vec![], crew_payment(crew)).unwrap());
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Dredger's Insight: when it enters, mill four, then you may put an
/// artifact, creature or land card from among the milled cards into your
/// hand (not an instant); a creature leaving the graveyard gains 1 life.
#[test]
fn dredgers_insight_mills_four_and_takes_a_card_and_gains_life() {
    let position = || {
        Scenario::new()
            .hand(P0, &[DREDGERS_INSIGHT])
            .library(
                P0,
                &[
                    LIGHTNING_BOLT,
                    BEAR_CUB,
                    FOREST,
                    MOUNTAIN,
                    GREAT_GILDED_BOAT,
                ],
            )
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    // Take the creature: it leaves the graveyard, so gain 1 life.
    let s = settle(&cast0(&position(), &DREDGERS_INSIGHT, vec![]));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let milled: Vec<_> = s.player(P0).graveyard.clone();
    assert_eq!(milled.len(), 4);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't an artifact, creature or land"
    );
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = settle(&choose(&s, P0, vec![bear]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 21);
    // The boat is in the library's fifth place: untouched.
    assert_eq!(s.player(P0).library.len(), 1);

    // Take a land: it isn't an artifact or creature card, so no life.
    let s = settle(&cast0(&position(), &DREDGERS_INSIGHT, vec![]));
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = settle(&choose(&s, P0, vec![forest]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 20);

    // Take nothing.
    let s = settle(&cast0(&position(), &DREDGERS_INSIGHT, vec![]));
    let s = settle(&choose(&s, P0, vec![]));
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(s.player(P0).life, 20);
}

/// Earthrumbler: exile an artifact or creature card from your graveyard to
/// make it an artifact creature until end of turn; a land card can't pay.
#[test]
fn earthrumbler_becomes_a_creature_by_exiling_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTHRUMBLER, DREDGERS_INSIGHT])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .build();
    let rumbler = bf(&s, P0, &EARTHRUMBLER);
    assert!(!s.characteristics(rumbler).unwrap().is_creature());
    let i = ability_index(&s, rumbler, "Exile an artifact or creature card");
    let pay_with = |card: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::default()
    };
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(activate(&s, P0, rumbler, i, vec![], pay_with(forest)).is_err());
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = settle(&activate(&s, P0, rumbler, i, vec![], pay_with(bear)).unwrap());
    assert!(s.characteristics(rumbler).unwrap().is_creature());
    assert_eq!((s.power(rumbler), s.toughness(rumbler)), (Some(7), Some(6)));
    assert!(s.has_keyword(rumbler, Keyword::Vigilance));
    assert!(s.has_keyword(rumbler, Keyword::Trample));
    // Dredger's Insight: a creature card left the graveyard.
    assert_eq!(s.player(P0).life, 21);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
}

/// Earthrumbler's crew 3: tapping power 3 makes it a creature.
#[test]
fn earthrumbler_crews_with_power_three() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTHRUMBLER, JIBBIRIK_OMNIVORE])
        .build();
    let rumbler = bf(&s, P0, &EARTHRUMBLER);
    let beast = bf(&s, P0, &JIBBIRIK_OMNIVORE);
    let i = ability_index(&s, rumbler, "Crew");
    let s = resolve_top(&activate(&s, P0, rumbler, i, vec![], crew_payment(&[beast])).unwrap());
    assert!(s.characteristics(rumbler).unwrap().is_creature());
}

/// Elvish Refueler: "During your turn, as long as you haven't activated an
/// exhaust ability this turn, you may activate exhaust abilities as though
/// they haven't been activated. Exhaust — {1}{G}: Put a +1/+1 counter on
/// this creature." Once a turn, during your turn (rule 702.177b).
#[test]
fn elvish_refueler_reactivates_exhaust_abilities_once_each_of_your_turns() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_REFUELER, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let elf = bf(&s, P0, &ELVISH_REFUELER);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let exhaust = ability_index(&s, elf, "Exhaust");
    let pump = |s: &GameState, lands: &[ObjectId]| {
        activate(s, P0, elf, exhaust, vec![], Payment::tap(lands))
    };
    let s = resolve_top(&pump(&s, &forests[..2]).unwrap());
    assert_eq!(counters(&s, elf), 1);
    // An exhaust ability was activated this turn.
    assert!(pump(&s, &forests[2..]).is_err());
    // On your next turn it may be activated again, once.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = resolve_top(&pump(&s, &forests[..2]).unwrap());
    assert_eq!(counters(&s, elf), 2);
    assert!(pump(&s, &forests[2..]).is_err());
}

/// Fang-Druid Summoner: "When this creature enters, you may search your
/// library and/or graveyard for a creature card with no abilities, reveal
/// it, and put it into your hand." A card with flash isn't one.
#[test]
fn fang_druid_summoner_fetches_a_creature_card_with_no_abilities() {
    let s = Scenario::new()
        .hand(P0, &[FANG_DRUID_SUMMONER])
        .graveyard(P0, &[FANG_GUARDIAN, JIBBIRIK_OMNIVORE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast0(&s, &FANG_DRUID_SUMMONER, vec![]));
    let s = resolve_top(&s);
    let s = option(&option(&s, P0, 1), P0, 1); // yes; the graveyard
    let guardian = s.find_in_graveyard(P0, &FANG_GUARDIAN).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![guardian],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err(), "it has flash");
    let omnivore = s.find_in_graveyard(P0, &JIBBIRIK_OMNIVORE).unwrap();
    let s = choose(&s, P0, vec![omnivore]);
    assert!(s.find_in_hand(P0, &JIBBIRIK_OMNIVORE).is_some());
}

/// Fang Guardian: flash; when it enters, another target creature or Vehicle
/// you control gets +2/+2 until end of turn (a Vehicle that isn't a
/// creature counts; the opponent's creature doesn't).
#[test]
fn fang_guardian_pumps_another_creature_or_vehicle() {
    let position = || {
        Scenario::new()
            .hand(P0, &[FANG_GUARDIAN])
            .battlefield(P0, &[BEAR_CUB, GREAT_GILDED_BOAT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = cast0(&position(), &FANG_GUARDIAN, vec![]);
    let s = resolve_top(&s);
    let guardian = bf(&s, P0, &FANG_GUARDIAN);
    let enemy = bf(&s, P1, &GRIZZLY_BEARS);
    for illegal in [guardian, enemy] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    let s = settle(&trigger_targets(&s, vec![obj(boat)]));
    assert_eq!(pt(&s, boat), (Some(6), Some(6)));
    assert_eq!(
        (s.power(guardian), s.toughness(guardian)),
        (Some(4), Some(2))
    );

    let s = resolve_top(&cast0(&position(), &FANG_GUARDIAN, vec![]));
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&trigger_targets(&s, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

/// Greenbelt Guardian: {G}: target creature gains trample; exhaust {3}{G}:
/// three +1/+1 counters on itself, once only.
#[test]
fn greenbelt_guardian_grants_trample_and_exhausts_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENBELT_GUARDIAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let guardian = bf(&s, P0, &GREENBELT_GUARDIAN);
    let enemy = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, guardian, "gains trample");
    let s = resolve_top(
        &activate(&s, P0, guardian, i, vec![obj(enemy)], Payment::from_pool()).unwrap(),
    );
    assert!(s.has_keyword(enemy, Keyword::Trample));
    let j = ability_index(&s, guardian, "Exhaust");
    let s = resolve_top(&activate(&s, P0, guardian, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, guardian), 3);
    assert_eq!(s.power(guardian), Some(5));
    assert!(activate(&s, P0, guardian, j, vec![], Payment::from_pool()).is_err());
}

/// Hazard of the Dunes: reach and trample; exhaust {6}{G}: three +1/+1
/// counters, once only.
#[test]
fn hazard_of_the_dunes_exhausts_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HAZARD_OF_THE_DUNES])
        .mana(P0, ManaType::Green, 14)
        .build();
    let hazard = bf(&s, P0, &HAZARD_OF_THE_DUNES);
    assert!(s.has_keyword(hazard, Keyword::Reach));
    assert!(s.has_keyword(hazard, Keyword::Trample));
    let i = ability_index(&s, hazard, "Exhaust");
    let s = resolve_top(&activate(&s, P0, hazard, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(hazard), s.toughness(hazard)), (Some(7), Some(7)));
    assert!(activate(&s, P0, hazard, i, vec![], Payment::from_pool()).is_err());
}

/// Jibbirik Omnivore and Terrian, World Tyrant: vanilla creatures.
#[test]
fn jibbirik_omnivore_and_terrian_are_vanilla_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[JIBBIRIK_OMNIVORE, TERRIAN_WORLD_TYRANT])
        .build();
    let beast = bf(&s, P0, &JIBBIRIK_OMNIVORE);
    let terrian = bf(&s, P0, &TERRIAN_WORLD_TYRANT);
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(3), Some(2)));
    assert_eq!((s.power(terrian), s.toughness(terrian)), (Some(9), Some(7)));
    let c = s.characteristics(terrian).unwrap();
    assert!(c.has_subtype("Dinosaur") && c.has_subtype("Ooze"));
    assert!(s.abilities_of(beast).is_empty());
    assert!(s.abilities_of(terrian).is_empty());
}

/// Lumbering Worldwagon: its power is the number of lands you control;
/// when it enters you may fetch a basic land tapped (or decline); crew 4
/// and the same search when it attacks.
#[test]
fn lumbering_worldwagon_counts_lands_and_fetches_a_basic() {
    let position = || {
        Scenario::new()
            .hand(P0, &[LUMBERING_WORLDWAGON])
            .battlefield(P0, &[FOREST, FOREST])
            .library(P0, &[LIGHTNING_BOLT, MOUNTAIN])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    // Enters: yes.
    let s = settle(&cast0(&position(), &LUMBERING_WORLDWAGON, vec![]));
    let s = option(&s, P0, 1);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = settle(&choose(&s, P0, vec![mountain]));
    let wagon = bf(&s, P0, &LUMBERING_WORLDWAGON);
    let fetched = bf(&s, P0, &MOUNTAIN);
    assert!(s.object(fetched).unwrap().tapped);
    assert_eq!(pt(&s, wagon), (Some(3), Some(4)));
    // Enters: no.
    let s = settle(&cast0(&position(), &LUMBERING_WORLDWAGON, vec![]));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    let wagon = bf(&s, P0, &LUMBERING_WORLDWAGON);
    assert_eq!(pt(&s, wagon).0, Some(2));

    // Attacks: crewed by power 4 (3 + 2), then the search.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[LUMBERING_WORLDWAGON, JIBBIRIK_OMNIVORE, BEAR_CUB, FOREST],
        )
        .library(P0, &[MOUNTAIN])
        .unknown_library(P1, 3)
        .build();
    let wagon = bf(&s, P0, &LUMBERING_WORLDWAGON);
    let crew = [bf(&s, P0, &JIBBIRIK_OMNIVORE), bf(&s, P0, &BEAR_CUB)];
    let s = crew_and_reach_attackers(&s, wagon, &crew);
    let s = attack(&s, P0, &[wagon], P1);
    let s = option(&settle(&s), P0, 1);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = settle(&choose(&s, P0, vec![mountain]));
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// March of the World Ooze: creatures you control are 6/6 Oozes; whenever an
/// opponent casts a spell on your turn you get a 3/3 Elephant (itself 6/6
/// under the first ability); not on their own turn.
#[test]
fn march_of_the_world_ooze_makes_oozes_and_elephants() {
    let s = Scenario::new()
        .battlefield(P0, &[MARCH_OF_THE_WORLD_OOZE, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let c = s.characteristics(bear).unwrap();
    assert!(c.has_subtype("Ooze") && c.has_subtype("Bear"));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(6), Some(6)));
    let enemy = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.power(enemy), Some(2), "only your creatures");

    // P0 passes; P1 casts a spell on P0's turn.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let elephant = bf(&s, P0, &token_ids::ELEPHANT_3_3_GREEN);
    assert_eq!(
        (s.power(elephant), s.toughness(elephant)),
        (Some(6), Some(6))
    );

    // On the opponent's own turn, nothing.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MARCH_OF_THE_WORLD_OOZE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);

    // Your own spell doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[MARCH_OF_THE_WORLD_OOZE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Migrating Ketradon: reach; gain 4 life as it enters; cycling {2}.
#[test]
fn migrating_ketradon_gains_life_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[MIGRATING_KETRADON])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = settle(&cast0(&s, &MIGRATING_KETRADON, vec![]));
    assert_eq!(s.player(P0).life, 24);
    assert!(s.has_keyword(bf(&s, P0, &MIGRATING_KETRADON), Keyword::Reach));

    let s = Scenario::new()
        .hand(P0, &[MIGRATING_KETRADON])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ketradon = s.find_in_hand(P0, &MIGRATING_KETRADON).unwrap();
    let i = ability_index(&s, ketradon, "cycling");
    let s = resolve_top(&activate(&s, P0, ketradon, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &MIGRATING_KETRADON).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Molt Tender: {T}: mill a card; {T}, exile a card from your graveyard:
/// add one mana of any color (not payable with an empty graveyard).
#[test]
fn molt_tender_mills_and_turns_graveyard_cards_into_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLT_TENDER])
        .library(P0, &[FOREST, MOUNTAIN])
        .build();
    let tender = bf(&s, P0, &MOLT_TENDER);
    let i = ability_index(&s, tender, "Mill a card");
    let s = resolve_top(&activate(&s, P0, tender, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.object(tender).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[MOLT_TENDER])
        .graveyard(P0, &[FOREST])
        .build();
    let tender = bf(&s, P0, &MOLT_TENDER);
    let j = s
        .abilities_of(tender)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    // Nothing to exile: refused.
    assert!(activate_for_mana(&s, P0, tender, j, Payment::default(), ManaType::Red).is_err());
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(forest)],
        ..Payment::default()
    };
    let s = activate_for_mana(&s, P0, tender, j, pay, ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_none());
    assert!(s.object(tender).unwrap().tapped);
}

/// Ooze Patrol: mill two, then a +1/+1 counter for each artifact and/or
/// creature card in your graveyard (the old ones count too).
#[test]
fn ooze_patrol_counts_artifact_and_creature_cards_after_milling() {
    let s = Scenario::new()
        .hand(P0, &[OOZE_PATROL])
        .graveyard(P0, &[GREAT_GILDED_BOAT, FOREST])
        .library(P0, &[BEAR_CUB, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast0(&s, &OOZE_PATROL, vec![]));
    let patrol = bf(&s, P0, &OOZE_PATROL);
    // Boat (already there) and Bear Cub (milled); the lands don't count.
    assert_eq!(counters(&s, patrol), 2);
    assert_eq!(s.power(patrol), Some(4));

    let s = Scenario::new()
        .hand(P0, &[OOZE_PATROL])
        .library(P0, &[FOREST, MOUNTAIN, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast0(&s, &OOZE_PATROL, vec![]));
    assert_eq!(counters(&s, bf(&s, P0, &OOZE_PATROL)), 0);
}

/// Oviya: creatures attacking an opponent have trample (not creatures that
/// don't attack); {G}, {T}: put a creature or Vehicle card from hand onto
/// the battlefield, and two +1/+1 counters on it if it's an artifact.
#[test]
fn oviya_grants_trample_to_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[OVIYA_AUTOMECH_ARTISAN, BEAR_CUB, GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let other = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(bear, Keyword::Trample));
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(!s.has_keyword(other, Keyword::Trample));
}

#[test]
fn oviya_puts_a_creature_or_vehicle_from_hand_onto_the_battlefield() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[OVIYA_AUTOMECH_ARTISAN])
            .hand(P0, &[BEAR_CUB, GREAT_GILDED_BOAT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let activate_oviya = |s: &GameState| {
        let oviya = bf(s, P0, &OVIYA_AUTOMECH_ARTISAN);
        let i = ability_index(s, oviya, "You may put a creature or Vehicle");
        resolve_top(&activate(s, P0, oviya, i, vec![], Payment::from_pool()).unwrap())
    };
    // A Vehicle is an artifact: two counters. The Bolt can't be chosen.
    let s = activate_oviya(&position());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let boat = s.find_in_hand(P0, &GREAT_GILDED_BOAT).unwrap();
    let s = settle(&choose(&s, P0, vec![boat]));
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    assert_eq!(counters(&s, boat), 2);
    // A plain creature: no counters.
    let s = activate_oviya(&position());
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = settle(&choose(&s, P0, vec![bear]));
    assert_eq!(counters(&s, bf(&s, P0, &BEAR_CUB)), 0);
    // Declined.
    let s = activate_oviya(&position());
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &GREAT_GILDED_BOAT).is_some());
}

/// Plow Through: either your creature fights an opponent's creature (not
/// your own), or destroy target Vehicle.
#[test]
fn plow_through_fights_or_destroys_a_vehicle() {
    let position = || {
        Scenario::new()
            .hand(P0, &[PLOW_THROUGH])
            .battlefield(P0, &[BEAR_CUB, GREAT_GILDED_BOAT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = position();
    let bear = bf(&s, P0, &BEAR_CUB);
    let enemy = bf(&s, P1, &GRIZZLY_BEARS);
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    assert!(
        try_cast_mode(&s, vec![obj(bear), obj(bear)], Some(0)).is_err(),
        "the second target must be an opponent's creature"
    );
    assert!(
        try_cast_mode(&s, vec![obj(boat)], Some(0)).is_err(),
        "a noncreature Vehicle can't fight"
    );
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &PLOW_THROUGH,
        vec![obj(bear), obj(enemy)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(after.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(after.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    assert!(
        try_cast_mode(&s, vec![obj(bear)], Some(1)).is_err(),
        "a creature that isn't a Vehicle"
    );
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &PLOW_THROUGH,
        vec![obj(boat)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(after.find_in_graveyard(P0, &GREAT_GILDED_BOAT).is_some());
    assert!(after.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

fn try_cast_mode(
    s: &GameState,
    targets: Vec<Target>,
    mode: Option<usize>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &PLOW_THROUGH).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(mode)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Pothole Mole: mill three, then you may return a land card from your
/// graveyard (milled or not) to your hand; not a nonland card.
#[test]
fn pothole_mole_mills_three_and_returns_a_land() {
    let position = || {
        Scenario::new()
            .hand(P0, &[POTHOLE_MOLE])
            .graveyard(P0, &[MOUNTAIN])
            .library(P0, &[FOREST, BEAR_CUB, LIGHTNING_BOLT, ISLAND])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    // The milled Forest.
    let s = settle(&cast0(&position(), &POTHOLE_MOLE, vec![]));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert_eq!(s.player(P0).graveyard.len(), 4);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = settle(&choose(&s, P0, vec![forest]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // The land that was there already.
    let s = settle(&cast0(&position(), &POTHOLE_MOLE, vec![]));
    let mountain = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let s = settle(&choose(&s, P0, vec![mountain]));
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    // Declined.
    let s = settle(&cast0(&position(), &POTHOLE_MOLE, vec![]));
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Regal Imperiosaur: other Dinosaurs you control get +1/+1, nothing else.
#[test]
fn regal_imperiosaur_buffs_other_dinosaurs_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[REGAL_IMPERIOSAUR, TERRIAN_WORLD_TYRANT, BEAR_CUB])
        .battlefield(P1, &[MIGRATING_KETRADON])
        .build();
    let regal = bf(&s, P0, &REGAL_IMPERIOSAUR);
    assert_eq!((s.power(regal), s.toughness(regal)), (Some(5), Some(4)));
    let terrian = bf(&s, P0, &TERRIAN_WORLD_TYRANT);
    assert_eq!(
        (s.power(terrian), s.toughness(terrian)),
        (Some(10), Some(8))
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(2));
    let ketradon = bf(&s, P1, &MIGRATING_KETRADON);
    assert_eq!(s.power(ketradon), Some(6));
}

/// Rise from the Wreck: "Return up to one target creature card, up to one
/// target Mount card, up to one target Vehicle card, and up to one target
/// creature card with no abilities from your graveyard to your hand."
#[test]
fn rise_from_the_wreck_returns_up_to_four_kinds_of_card() {
    let mount = CardDefinition::creature(
        OracleId::new("test-dft-mount"),
        "Test Mount",
        "{2}",
        &["Horse", "Mount"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance]);
    let s = Scenario::new()
        .hand(P0, &[RISE_FROM_THE_WRECK])
        .graveyard(
            P0,
            &[FANG_GUARDIAN, ROCKETEER_BOOSTBUGGY, JIBBIRIK_OMNIVORE],
        )
        .card_in_graveyard(P0, mount)
        .mana(P0, ManaType::Green, 3)
        .build();
    let guardian = s.find_in_graveyard(P0, &FANG_GUARDIAN).unwrap();
    let buggy = s.find_in_graveyard(P0, &ROCKETEER_BOOSTBUGGY).unwrap();
    let omnivore = s.find_in_graveyard(P0, &JIBBIRIK_OMNIVORE).unwrap();
    let mount = s.find_in_graveyard_named(P0, "Test Mount").unwrap();
    // Fang Guardian has flash: not "with no abilities".
    assert!(
        try_cast(
            &s,
            P0,
            &RISE_FROM_THE_WRECK,
            vec![obj(omnivore), obj(mount), obj(buggy), obj(guardian)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let s = resolve_top(&cast0(
        &s,
        &RISE_FROM_THE_WRECK,
        vec![obj(guardian), obj(mount), obj(buggy), obj(omnivore)],
    ));
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 1, "only the sorcery");
}

/// Run Over: your creature deals damage equal to its power to an opponent's
/// creature; costs {1} less if it targets a Mount or Vehicle you control.
#[test]
fn run_over_deals_damage_and_costs_less_with_a_vehicle() {
    let position = |green: u32| {
        Scenario::new()
            .hand(P0, &[RUN_OVER])
            .battlefield(P0, &[BEAR_CUB, VELOHEART_BIKE])
            .battlefield(P1, &[AGONASAUR_REX])
            .mana(P0, ManaType::Green, green)
            .build()
    };
    // A plain creature: {1}{G}, damage equal to its power (2).
    let s = position(1);
    let bear = bf(&s, P0, &BEAR_CUB);
    let rex = bf(&s, P1, &AGONASAUR_REX);
    assert!(
        try_cast(
            &s,
            P0,
            &RUN_OVER,
            vec![obj(bear), obj(rex)],
            Payment::from_pool()
        )
        .is_err(),
        "no discount for a Bear"
    );
    let s = position(2);
    let s = resolve_top(&cast0(&s, &RUN_OVER, vec![obj(bear), obj(rex)]));
    assert_eq!(s.object(rex).unwrap().damage, 2);
    // Your own creature isn't a legal second target.
    let s = position(2);
    assert!(
        try_cast(
            &s,
            P0,
            &RUN_OVER,
            vec![obj(bear), obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );

    // A crewed Vehicle (a Vehicle you control, and a creature): {G}, and
    // its power (4) is the damage.
    let s = position(1);
    let bike = bf(&s, P0, &VELOHEART_BIKE);
    let i = ability_index(&s, bike, "Crew");
    let s = resolve_top(&activate(&s, P0, bike, i, vec![], crew_payment(&[bear])).unwrap());
    let s = resolve_top(&cast0(&s, &RUN_OVER, vec![obj(bike), obj(rex)]));
    assert_eq!(s.object(rex).unwrap().damage, 4);
}

/// Silken Strength: flash Aura on a creature or Vehicle; untaps it, +1/+2
/// and reach.
#[test]
fn silken_strength_untaps_and_buffs_a_creature_or_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[SILKEN_STRENGTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let mut s = s;
    s.object_mut(bear).unwrap().tapped = true;
    let s = settle(&cast0(&s, &SILKEN_STRENGTH, vec![obj(bear)]));
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Reach));

    // A noncreature Vehicle; a land is not a legal target.
    let s = Scenario::new()
        .hand(P0, &[SILKEN_STRENGTH])
        .battlefield(P0, &[GREAT_GILDED_BOAT, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = bf(&s, P0, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &SILKEN_STRENGTH,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let boat = bf(&s, P0, &GREAT_GILDED_BOAT);
    let s = settle(&cast0(&s, &SILKEN_STRENGTH, vec![obj(boat)]));
    assert_eq!(pt(&s, boat), (Some(5), Some(6)));
    assert!(s.has_keyword(boat, Keyword::Reach));
}

/// Stampeding Scurryfoot: exhaust {3}{G}: a +1/+1 counter on it and a 3/3
/// Elephant, once only.
#[test]
fn stampeding_scurryfoot_exhausts_for_a_counter_and_an_elephant() {
    let s = Scenario::new()
        .battlefield(P0, &[STAMPEDING_SCURRYFOOT])
        .mana(P0, ManaType::Green, 8)
        .build();
    let foot = bf(&s, P0, &STAMPEDING_SCURRYFOOT);
    let i = ability_index(&s, foot, "Exhaust");
    let s = resolve_top(&activate(&s, P0, foot, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, foot), 1);
    let elephant = bf(&s, P0, &token_ids::ELEPHANT_3_3_GREEN);
    assert_eq!(
        (s.power(elephant), s.toughness(elephant)),
        (Some(3), Some(3))
    );
    assert!(activate(&s, P0, foot, i, vec![], Payment::from_pool()).is_err());
}

/// Thunderous Velocipede: each other Vehicle and creature you control
/// enters with one more +1/+1 counter if its mana value is 4 or less,
/// otherwise three; not itself, not the opponent's.
#[test]
fn thunderous_velocipede_adds_counters_by_mana_value() {
    let position = || {
        Scenario::new()
            .hand(P0, &[BEAR_CUB, AGONASAUR_REX, VELOHEART_BIKE])
            .battlefield(P0, &[THUNDEROUS_VELOCIPEDE])
            .mana(P0, ManaType::Green, 10)
            .build()
    };
    let s = settle(&cast0(&position(), &BEAR_CUB, vec![]));
    assert_eq!(counters(&s, bf(&s, P0, &BEAR_CUB)), 1);
    let s = settle(&cast0(&position(), &AGONASAUR_REX, vec![]));
    assert_eq!(counters(&s, bf(&s, P0, &AGONASAUR_REX)), 3);
    // A Vehicle (mana value 3).
    let s = settle(&cast0(&position(), &VELOHEART_BIKE, vec![]));
    assert_eq!(counters(&s, bf(&s, P0, &VELOHEART_BIKE)), 1);
    // The opponent's creature and the Velocipede itself get none.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .battlefield(P0, &[THUNDEROUS_VELOCIPEDE])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, bf(&s, P1, &BEAR_CUB)), 0);
    let s = Scenario::new()
        .hand(P0, &[THUNDEROUS_VELOCIPEDE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast0(&s, &THUNDEROUS_VELOCIPEDE, vec![]));
    assert_eq!(counters(&s, bf(&s, P0, &THUNDEROUS_VELOCIPEDE)), 0);
}

/// Veloheart Bike: gain 2 life as it enters; {T}: add one mana of any
/// color.
#[test]
fn veloheart_bike_gains_life_and_taps_for_mana() {
    let s = Scenario::new()
        .hand(P0, &[VELOHEART_BIKE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast0(&s, &VELOHEART_BIKE, vec![]));
    assert_eq!(s.player(P0).life, 22);

    let s = Scenario::new().battlefield(P0, &[VELOHEART_BIKE]).build();
    let bike = bf(&s, P0, &VELOHEART_BIKE);
    let i = s
        .abilities_of(bike)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, bike, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(bike).unwrap().tapped);
}

/// Taps `creatures` to pay a saddle cost.
fn saddle_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

/// Saddles `mount` with `with`, resolves the ability and advances to the
/// declaration of attackers.
fn saddle_and_attack_step(s: &GameState, mount: ObjectId, with: &[ObjectId]) -> GameState {
    let i = ability_index(s, mount, "Saddle");
    let s = resolve_top(&activate(s, P0, mount, i, vec![], saddle_payment(with)).unwrap());
    assert!(s.object(mount).unwrap().saddled);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Alacrian Jaguar: "Vigilance. Whenever this creature attacks while
/// saddled, it gets +2/+2 until end of turn. Saddle 1."
#[test]
fn alacrian_jaguar_grows_when_it_attacks_saddled() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[ALACRIAN_JAGUAR, GRIZZLY_BEARS])
            .build()
    };
    let s = position();
    let jaguar = bf(&s, P0, &ALACRIAN_JAGUAR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(jaguar, Keyword::Vigilance));
    let s = saddle_and_attack_step(&s, jaguar, &[bears]);
    let s = resolve_top(&attack(&s, P0, &[jaguar], P1));
    assert_eq!(pt(&s, jaguar), (Some(6), Some(6)));

    let s = position();
    let jaguar = bf(&s, P0, &ALACRIAN_JAGUAR);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[jaguar], P1);
    assert!(s.stack.is_empty());
    assert_eq!(pt(&s, jaguar), (Some(4), Some(4)));
}

/// Autarch Mammoth: "When this creature enters and whenever it attacks
/// while saddled, create a 3/3 green Elephant creature token. Saddle 5."
#[test]
fn autarch_mammoth_makes_an_elephant_on_entering_and_when_attacking_saddled() {
    let s = Scenario::new()
        .hand(P0, &[AUTARCH_MAMMOTH])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = settle(&cast0(&s, &AUTARCH_MAMMOTH, vec![]));
    assert!(s.find_on_battlefield_named(P0, "Elephant Token").is_some());

    let s = Scenario::new()
        .battlefield(P0, &[AUTARCH_MAMMOTH, SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let mammoth = bf(&s, P0, &AUTARCH_MAMMOTH);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // Saddle 5: 4 + 2 power.
    let s = saddle_and_attack_step(&s, mammoth, &[angel, bears]);
    let s = settle(&attack(&s, P0, &[mammoth], P1));
    assert!(s.find_on_battlefield_named(P0, "Elephant Token").is_some());

    let s = Scenario::new().battlefield(P0, &[AUTARCH_MAMMOTH]).build();
    let mammoth = bf(&s, P0, &AUTARCH_MAMMOTH);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mammoth], P1);
    assert!(s.stack.is_empty(), "unsaddled attack makes no Elephant");
}

/// Defend the Rider: "Choose one — Target permanent you control gains
/// hexproof and indestructible until end of turn; or create a 1/1 colorless
/// Pilot creature token with 'This token saddles Mounts and crews Vehicles as
/// though its power were 2 greater.'"
#[test]
fn defend_the_rider_protects_a_permanent_or_makes_a_pilot() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DEFEND_THE_RIDER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast_rider(&s, vec![obj(angel)], 0).is_err(),
        "an opponent's permanent"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DEFEND_THE_RIDER,
        vec![obj(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(s.has_keyword(bears, Keyword::Indestructible));

    let s = Scenario::new()
        .hand(P0, &[DEFEND_THE_RIDER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DEFEND_THE_RIDER,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let pilot = s.find_on_battlefield_named(P0, "Pilot Token").unwrap();
    assert_eq!(pt(&s, pilot), (Some(1), Some(1)));
}

fn try_cast_rider(
    s: &GameState,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &DEFEND_THE_RIDER).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// District Mascot: "This creature enters with a +1/+1 counter on it.
/// {1}{G}, Remove two +1/+1 counters from this creature: Destroy target
/// artifact. Whenever this creature attacks while saddled, put a +1/+1
/// counter on it. Saddle 1."
#[test]
fn district_mascot_enters_with_a_counter_and_grows_when_saddled() {
    let s = Scenario::new()
        .hand(P0, &[DISTRICT_MASCOT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast0(&s, &DISTRICT_MASCOT, vec![]));
    let mascot = bf(&s, P0, &DISTRICT_MASCOT);
    assert_eq!(counters(&s, mascot), 1);
    assert_eq!(pt(&s, mascot), (Some(1), Some(1)));

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[DISTRICT_MASCOT])
        .counters(P0, &DISTRICT_MASCOT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let mascot = bf(&s, P0, &DISTRICT_MASCOT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = saddle_and_attack_step(&s, mascot, &[bears]);
    let s = resolve_top(&attack(&s, P0, &[mascot], P1));
    assert_eq!(counters(&s, mascot), 2);
}

#[test]
fn district_mascot_removes_two_counters_to_destroy_an_artifact() {
    let position = |n: u32| {
        Scenario::new()
            .battlefield(P0, &[DISTRICT_MASCOT])
            .counters(P0, &DISTRICT_MASCOT, CounterKind::PlusOnePlusOne, n)
            .battlefield(P1, &[GREAT_GILDED_BOAT, SERRA_ANGEL])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = position(3);
    let mascot = bf(&s, P0, &DISTRICT_MASCOT);
    let boat = bf(&s, P1, &GREAT_GILDED_BOAT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, mascot, "Destroy target artifact");
    assert!(
        activate(&s, P0, mascot, i, vec![obj(angel)], Payment::from_pool()).is_err(),
        "not an artifact"
    );
    let s =
        resolve_top(&activate(&s, P0, mascot, i, vec![obj(boat)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &GREAT_GILDED_BOAT).is_some());
    assert_eq!(counters(&s, mascot), 1);

    let s = position(1);
    let mascot = bf(&s, P0, &DISTRICT_MASCOT);
    let boat = bf(&s, P1, &GREAT_GILDED_BOAT);
    assert!(
        activate(&s, P0, mascot, i, vec![obj(boat)], Payment::from_pool()).is_err(),
        "only one counter"
    );
}

/// Loxodon Surveyor: "Max speed — {3}, Exile this card from your graveyard:
/// Draw a card."
#[test]
fn loxodon_surveyor_draws_from_the_graveyard_at_max_speed() {
    let build = |speed: u32| {
        Scenario::new()
            .graveyard(P0, &[LOXODON_SURVEYOR])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 3)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let id = s.find_in_graveyard(P0, &LOXODON_SURVEYOR).unwrap();
    let i = ability_index(&s, id, "Exile this card");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
    let s = build(4);
    let id = s.find_in_graveyard(P0, &LOXODON_SURVEYOR).unwrap();
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Point the Way: "{3}{G}, Sacrifice this enchantment: Search your library
/// for up to X basic land cards, where X is your speed. Put those cards onto
/// the battlefield tapped, then shuffle."
#[test]
fn point_the_way_fetches_as_many_basics_as_your_speed() {
    let s = Scenario::new()
        .hand(P0, &[POINT_THE_WAY])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast0(&s, &POINT_THE_WAY, vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).speed, Some(1));

    let position = |speed: u32| {
        Scenario::new()
            .battlefield(P0, &[POINT_THE_WAY])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Green, 4)
            .speed(P0, speed)
            .build()
    };
    for (speed, lands) in [(1, 1), (3, 3)] {
        let s = position(speed);
        let id = bf(&s, P0, &POINT_THE_WAY);
        let i = ability_index(&s, id, "Search your library");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        let mut s = s;
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            let forests: Vec<ObjectId> = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseCards { candidates, .. },
                    ..
                }) => candidates.clone(),
                other => panic!("unexpected {other:?}"),
            };
            s = choose(&s, P0, forests.into_iter().take(lands).collect());
        }
        let forests = s
            .battlefield
            .iter()
            .filter(|id| {
                s.object(**id)
                    .is_some_and(|o| o.card.oracle_id == Some(FOREST) && o.tapped)
            })
            .count();
        assert_eq!(forests, lands, "speed {speed}");
    }
}

/// Venomsac Lagac: "Deathtouch. Whenever this creature attacks while
/// saddled, it gets +0/+3 until end of turn. Saddle 2."
#[test]
fn venomsac_lagac_gets_toughness_when_it_attacks_saddled() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[VENOMSAC_LAGAC, GRIZZLY_BEARS])
            .build()
    };
    let s = position();
    let lagac = bf(&s, P0, &VENOMSAC_LAGAC);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(lagac, Keyword::Deathtouch));
    let s = saddle_and_attack_step(&s, lagac, &[bears]);
    let s = resolve_top(&attack(&s, P0, &[lagac], P1));
    assert_eq!(pt(&s, lagac), (Some(2), Some(4)));

    let s = position();
    let lagac = bf(&s, P0, &VENOMSAC_LAGAC);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lagac], P1);
    assert_eq!(pt(&s, lagac), (Some(2), Some(1)));
}

/// Webstrike Elite: "Cycling {X}{G}{G}. When you cycle this card, destroy
/// up to one target artifact or enchantment with mana value X." X is the
/// X paid for cycling (rule 107.3e).
#[test]
fn webstrike_elite_destroys_an_artifact_with_mana_value_x_when_cycled() {
    let three = CardDefinition::artifact(OracleId::new("test-dft-three"), "Three Rock", "{3}");
    let s = Scenario::new()
        .hand(P0, &[WEBSTRIKE_ELITE])
        .unknown_library(P0, 2)
        .battlefield(P1, &[ROCKETEER_BOOSTBUGGY])
        .permanent(P1, three)
        .mana(P0, ManaType::Green, 4)
        .build();
    let elite = s.find_in_hand(P0, &WEBSTRIKE_ELITE).unwrap();
    let buggy = bf(&s, P1, &ROCKETEER_BOOSTBUGGY);
    let rock = s.find_on_battlefield_named(P1, "Three Rock").unwrap();
    let i = ability_index(&s, elite, "Cycling");
    let s = activate_x(&s, P0, elite, i, vec![], Payment::from_pool(), 2).unwrap();
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(rock)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err(), "mana value 3");
    let s = settle(&choose_targets(&s, P0, vec![obj(buggy)]));
    assert!(s.find_in_graveyard(P1, &ROCKETEER_BOOSTBUGGY).is_some());
    assert!(s.find_on_battlefield_named(P1, "Three Rock").is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Afterburner Expert: "Exhaust — {2}{G}{G}: Put two +1/+1 counters on this
/// creature. Whenever you activate an exhaust ability, return this card from
/// your graveyard to the battlefield."
#[test]
fn afterburner_expert_exhausts_for_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[AFTERBURNER_EXPERT])
        .mana(P0, ManaType::Green, 8)
        .build();
    let expert = bf(&s, P0, &AFTERBURNER_EXPERT);
    let i = ability_index(&s, expert, "Exhaust");
    let s = settle(&activate(&s, P0, expert, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, expert), 2);
    assert_eq!(pt(&s, expert), (Some(6), Some(4)));
    assert!(activate(&s, P0, expert, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn afterburner_expert_returns_from_the_graveyard_when_you_activate_exhaust() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENBELT_GUARDIAN])
        .graveyard(P0, &[AFTERBURNER_EXPERT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let guardian = bf(&s, P0, &GREENBELT_GUARDIAN);
    let j = ability_index(&s, guardian, "Exhaust");
    let s = settle(&activate(&s, P0, guardian, j, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &AFTERBURNER_EXPERT).is_some());
    assert!(s.find_in_graveyard(P0, &AFTERBURNER_EXPERT).is_none());
    assert_eq!(counters(&s, guardian), 3, "the exhaust ability resolved");
}

#[test]
fn afterburner_expert_ignores_an_opponents_exhaust_and_a_non_exhaust_ability() {
    let s = Scenario::new()
        .battlefield(P1, &[GREENBELT_GUARDIAN])
        .graveyard(P0, &[AFTERBURNER_EXPERT])
        .active_player(P1)
        .mana(P1, ManaType::Green, 4)
        .build();
    let guardian = bf(&s, P1, &GREENBELT_GUARDIAN);
    let j = ability_index(&s, guardian, "Exhaust");
    let s = settle(&activate(&s, P1, guardian, j, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &AFTERBURNER_EXPERT).is_some());

    // Your own non-exhaust ability doesn't return it either.
    let s = Scenario::new()
        .battlefield(P0, &[GREENBELT_GUARDIAN, GRIZZLY_BEARS])
        .graveyard(P0, &[AFTERBURNER_EXPERT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let guardian = bf(&s, P0, &GREENBELT_GUARDIAN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, guardian, "gains trample");
    let s = settle(&activate(&s, P0, guardian, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &AFTERBURNER_EXPERT).is_some());
}
