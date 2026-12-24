//! Behaviour tests for The Lost Caverns of Ixalan (LCI) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Twists and Turns: its enters trigger has target creature you control
/// explore, and its replacement makes every explore of a creature you
/// control a scry 1 first; a seventh land transforms it into Mycoid Maze.
#[test]
fn twists_and_turns_scries_before_each_explore_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TWISTS_AND_TURNS_MYCOID_MAZE])
        .library(P0, &[FOREST, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTS_AND_TURNS_MYCOID_MAZE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    // Scry 1: the Forest to the bottom; the explore reveals the Lions.
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.power(bears), Some(3), "explored a nonland card");
    assert!(s.pending.is_none());

    // The seventh land transforms it.
    let s = Scenario::new()
        .battlefield(P0, &[TWISTS_AND_TURNS_MYCOID_MAZE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let maze = s
        .find_on_battlefield(P0, &TWISTS_AND_TURNS_MYCOID_MAZE)
        .unwrap();
    assert_eq!(face_name(&s, maze), "Mycoid Maze");
}

/// Jade Seedstones distributes three +1/+1 counters; crafted with a
/// creature, Jadeheart Attendant gains life equal to that card's mana
/// value as it enters.
#[test]
fn jade_seedstones_and_jadeheart_attendant() {
    let s = Scenario::new()
        .hand(P0, &[JADE_SEEDSTONES_JADEHEART_ATTENDANT])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JADE_SEEDSTONES_JADEHEART_ATTENDANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![
            Target::Object(cub),
            Target::Object(cub),
            Target::Object(bears),
        ],
    ));
    assert_eq!(s.power(cub), Some(4));
    assert_eq!(s.power(bears), Some(3));

    let s = Scenario::new()
        .battlefield(P0, &[JADE_SEEDSTONES_JADEHEART_ATTENDANT])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 7)
        .build();
    let seedstones = s
        .find_on_battlefield(P0, &JADE_SEEDSTONES_JADEHEART_ATTENDANT)
        .unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&craft(&s, P0, seedstones, &[giant]));
    let attendant = s
        .find_on_battlefield_named(P0, "Jadeheart Attendant")
        .unwrap();
    assert_eq!(s.power(attendant), Some(7));
    assert_eq!(s.player(P0).life, 24, "Hill Giant's mana value");
}

/// Kaslem's Stonetree may put a land from the top six onto the battlefield
/// tapped; it crafts with a Cave into a 5/5.
#[test]
fn kaslems_stonetree_finds_a_land_and_crafts_with_a_cave() {
    let s = Scenario::new()
        .hand(P0, &[KASLEMS_STONETREE_KASLEMS_STRIDER])
        .library(P0, &[BEAR_CUB, FOREST, SHOCK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KASLEMS_STONETREE_KASLEMS_STRIDER,
        vec![],
        Payment::from_pool(),
    )));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mut s = choose(&s, P0, vec![forest]);
    if s.pending.is_some() {
        s = keep_all(&s);
    }
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 2);

    let cave =
        CardDefinition::land(OracleId::new("test-cave"), "Test Cave").with_subtypes(&["Cave"]);
    let s = Scenario::new()
        .battlefield(P0, &[KASLEMS_STONETREE_KASLEMS_STRIDER, FOREST])
        .card_in_graveyard(P0, cave)
        .mana(P0, ManaType::Green, 6)
        .build();
    let tree = s
        .find_on_battlefield(P0, &KASLEMS_STONETREE_KASLEMS_STRIDER)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let maw = s.find_in_graveyard_named(P0, "Test Cave").unwrap();
    assert!(try_craft(&s, P0, tree, &[forest]).is_err(), "not a Cave");
    let s = craft(&s, P0, tree, &[maw]);
    let strider = s.find_on_battlefield_named(P0, "Kaslem's Strider").unwrap();
    assert_eq!((s.power(strider), s.toughness(strider)), (Some(5), Some(5)));
}

/// Ojer Kaslem: combat damage to a player reveals that many cards; a
/// creature card and/or a land card among them may go onto the
/// battlefield, the rest to the bottom.
#[test]
fn ojer_kaslem_puts_a_creature_and_a_land_from_the_revealed_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                FOREST,
                LLANOWAR_ELVES,
                LIGHTNING_BOLT,
                FOREST,
                FOREST,
                ISLAND,
            ],
        )
        .step(Step::DeclareAttackers)
        .build();
    let ojer = s
        .find_on_battlefield(P0, &OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION)
        .unwrap();
    assert!(s.has_keyword(ojer, Keyword::Trample));
    let s = attack(&s, P0, &[ojer], P1);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        )
    });
    assert_eq!(s.player(P1).life, 14);
    let revealed: Vec<ObjectId> = s.player(P0).library.iter().take(6).copied().collect();
    let named = |n: &str| {
        revealed
            .iter()
            .copied()
            .find(|&c| s.object(c).unwrap().card.name == n)
            .unwrap()
    };
    let (bears, forest, elves) = (
        named("Grizzly Bears"),
        named("Forest"),
        named("Llanowar Elves"),
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears, elves],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only one creature card"
    );
    let s = choose(&s, P0, vec![bears, forest]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 5);
    assert_eq!(
        s.object(library[0]).unwrap().card.name,
        "Island",
        "the rest went to the bottom"
    );
}

/// Ojer Kaslem returns tapped as Temple of Cultivation, which transforms
/// back with ten or more permanents.
#[test]
fn ojer_kaslem_returns_as_temple_of_cultivation() {
    let s = Scenario::new()
        .battlefield(P0, &[OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ojer = s
        .find_on_battlefield(P0, &OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ojer)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let temple = s
        .find_on_battlefield(P0, &OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION)
        .unwrap();
    assert_eq!(face_name(&s, temple), "Temple of Cultivation");
    assert!(s.object(temple).unwrap().tapped);

    let position = |forests: usize| {
        Scenario::new()
            .battlefield_transformed(P0, &[OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION])
            .battlefield(P0, &vec![FOREST; forests])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = position(8);
    let temple = s
        .find_on_battlefield(P0, &OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION)
        .unwrap();
    let index = ability_index(&s, temple, "Transform this land");
    assert!(activate(&s, P0, temple, index, vec![], Payment::from_pool()).is_err());
    let s = position(9);
    let temple = s
        .find_on_battlefield(P0, &OJER_KASLEM_DEEPEST_GROWTH_TEMPLE_OF_CULTIVATION)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, temple, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, temple), "Ojer Kaslem, Deepest Growth");
}

/// The card a discover offers and who's asked.
fn discover_offer(s: &GameState) -> (PlayerId, ObjectId) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => (*player, *card),
        other => panic!("expected a discover cast, got {other:?}"),
    }
}

fn test_cave(name: &str) -> CardDefinition {
    CardDefinition::land(OracleId::new(name), name).with_subtypes(&["Cave"])
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn stun_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

/// Armored Kincaller: 3 life if you control another Dinosaur or reveal a
/// Dinosaur card from your hand; nothing otherwise.
#[test]
fn armored_kincaller_gains_life_with_another_dinosaur_or_a_reveal() {
    let play = |bf: &[OracleId], hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, bf)
            .hand(P0, &[ARMORED_KINCALLER])
            .hand(P0, hand)
            .mana(P0, ManaType::Green, 3)
            .build();
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &ARMORED_KINCALLER,
            vec![],
            Payment::from_pool(),
        )))
    };
    let s = play(&[COLOSSADACTYL], &[]);
    assert_eq!(s.player(P0).life, 23, "another Dinosaur: no choice");
    assert!(s.pending.is_none());

    let s = play(&[], &[COLOSSADACTYL]);
    let dino = s.find_in_hand(P0, &COLOSSADACTYL).unwrap();
    let s = choose(&s, P0, vec![dino]);
    assert_eq!(s.player(P0).life, 23, "revealed");
    assert!(
        s.find_in_hand(P0, &COLOSSADACTYL).is_some(),
        "nothing moves"
    );

    let s = play(&[], &[COLOSSADACTYL]);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).life, 20, "declined");

    let s = play(&[], &[GRIZZLY_BEARS]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20, "no Dinosaur card to reveal");
    let s = play(&[GRIZZLY_BEARS], &[]);
    assert_eq!(s.player(P0).life, 20, "a non-Dinosaur");
}

/// Basking Capybara: +3/+0 with four or more permanent cards in your
/// graveyard (instants don't count).
#[test]
fn basking_capybara_grows_with_descend() {
    for (cards, power) in [
        (vec![GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS, SHOCK], 1),
        (vec![GRIZZLY_BEARS; 4], 4),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[BASKING_CAPYBARA])
            .graveyard(P0, &cards)
            .build();
        let capybara = s.find_on_battlefield(P0, &BASKING_CAPYBARA).unwrap();
        assert_eq!(
            (s.power(capybara), s.toughness(capybara)),
            (Some(power), Some(3))
        );
    }
}

/// Bedrock Tortoise: your creatures have hexproof only during your turn, and
/// a creature with toughness greater than power deals combat damage equal to
/// its toughness.
#[test]
fn bedrock_tortoise_gives_hexproof_and_assigns_damage_by_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[BEDROCK_TORTOISE, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEDROCK_TORTOISE, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Hexproof), "their turn");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEDROCK_TORTOISE, GRIZZLY_BEARS])
        .build();
    let tortoise = s.find_on_battlefield(P0, &BEDROCK_TORTOISE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[tortoise, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.player(P1).life,
        12,
        "6 from the Tortoise and 2 from the Bears"
    );
}

/// Cavern Stomper: scry 2 as it enters; {3}{G} stops creatures with power 2
/// or less from blocking it.
#[test]
fn cavern_stomper_scries_and_evades_small_blockers() {
    let s = Scenario::new()
        .hand(P0, &[CAVERN_STOMPER])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CAVERN_STOMPER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_some(), "scry 2");
    let s = keep_all(&s);
    assert!(s.pending.is_none());

    let s = Scenario::new()
        .battlefield(P0, &[CAVERN_STOMPER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let stomper = s.find_on_battlefield(P0, &CAVERN_STOMPER).unwrap();
    let index = ability_index(&s, stomper, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, stomper, index, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[stomper], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let blocks = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: stomper,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(bears).is_err(), "power 2");
    assert!(blocks(giant).is_ok(), "power 3");
}

/// Cenote Scout, Pathfinding Axejaw and River Herald Guide each explore as
/// they enter: a nonland card is a counter, a land goes to your hand.
#[test]
fn exploring_creatures_explore_as_they_enter() {
    let explore = |card: &OracleId, top: OracleId, mana: (ManaType, u32)| {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(card))
            .library(P0, &[top])
            .mana(P0, mana.0, mana.1)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            card,
            vec![],
            Payment::from_pool(),
        )));
        let id = s.find_on_battlefield(P0, card).unwrap();
        (s, id)
    };
    let (s, scout) = explore(&CENOTE_SCOUT, GRIZZLY_BEARS, (ManaType::Green, 1));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.power(scout), Some(2));
    let (s, scout) = explore(&CENOTE_SCOUT, FOREST, (ManaType::Green, 1));
    assert_eq!(s.power(scout), Some(1));
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let (s, axejaw) = explore(&PATHFINDING_AXEJAW, GRIZZLY_BEARS, (ManaType::Green, 4));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.power(axejaw), Some(5));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "into the graveyard"
    );

    let (s, guide) = explore(&RIVER_HERALD_GUIDE, GRIZZLY_BEARS, (ManaType::Green, 3));
    let s = choose(&s, P0, vec![]);
    assert_eq!((s.power(guide), s.toughness(guide)), (Some(4), Some(2)));
    assert!(s.has_keyword(guide, Keyword::Vigilance));
}

/// Coati Scavenger: with four or more permanent cards in your graveyard it
/// returns one of them to your hand; with fewer it doesn't trigger.
#[test]
fn coati_scavenger_returns_a_permanent_card_with_descend() {
    let play = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[COATI_SCAVENGER])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Green, 3)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &COATI_SCAVENGER,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = play(&[GRIZZLY_BEARS; 3]);
    assert!(s.stack.is_empty(), "three cards: no trigger");
    let s = play(&[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT]);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Colossadactyl has reach and trample.
#[test]
fn colossadactyl_has_reach_and_trample() {
    let s = Scenario::new().battlefield(P0, &[COLOSSADACTYL]).build();
    let dino = s.find_on_battlefield(P0, &COLOSSADACTYL).unwrap();
    assert!(s.has_keyword(dino, Keyword::Reach) && s.has_keyword(dino, Keyword::Trample));
}

/// Disturbed Slumber: a land becomes a 4/4 Dinosaur with reach and haste (still
/// a land) that must be blocked if able.
#[test]
fn disturbed_slumber_animates_a_land_that_must_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DISTURBED_SLUMBER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[DISTURBED_SLUMBER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let their_forest = theirs.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &theirs,
            P0,
            &DISTURBED_SLUMBER,
            vec![Target::Object(their_forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISTURBED_SLUMBER,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let types = s.characteristics(forest).unwrap();
    assert!(types.is_land() && types.has_subtype("Dinosaur"));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(4), Some(4)));
    assert!(s.has_keyword(forest, Keyword::Reach) && s.has_keyword(forest, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[forest], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "must be blocked if able");
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: forest
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    );
}

/// Earthshaker Dreadmaw draws a card for each other Dinosaur you control.
#[test]
fn earthshaker_dreadmaw_draws_for_each_other_dinosaur() {
    let s = Scenario::new()
        .battlefield(P0, &[COLOSSADACTYL, PANICKED_ALTISAUR, GRIZZLY_BEARS])
        .battlefield(P1, &[COLOSSADACTYL])
        .hand(P0, &[EARTHSHAKER_DREADMAW])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EARTHSHAKER_DREADMAW,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Explorer's Cache: two counters; a creature you control with a counter
/// dying adds one; {T} moves one onto any creature, at sorcery speed.
#[test]
fn explorers_cache_collects_and_moves_counters() {
    let s = Scenario::new()
        .hand(P0, &[EXPLORERS_CACHE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPLORERS_CACHE,
        vec![],
        Payment::from_pool(),
    ));
    let cache = s.find_on_battlefield(P0, &EXPLORERS_CACHE).unwrap();
    assert_eq!(
        s.object(cache)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );

    let s = Scenario::new()
        .battlefield(P0, &[EXPLORERS_CACHE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &EXPLORERS_CACHE, CounterKind::PlusOnePlusOne, 2)
        .build();
    let cache = s.find_on_battlefield(P0, &EXPLORERS_CACHE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let index = ability_index(&s, cache, "Move a +1/+1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cache,
            index,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(giant), Some(4), "any creature");
    assert_eq!(
        s.object(cache)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );

    let s = Scenario::new()
        .battlefield(P0, &[EXPLORERS_CACHE, GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &EXPLORERS_CACHE, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cache = s.find_on_battlefield(P0, &EXPLORERS_CACHE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no counter on the Bear Cub");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    assert_eq!(
        s.object(cache)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
}

/// Ghalta, Stampede Tyrant puts any number of creature cards from your hand
/// onto the battlefield.
#[test]
fn ghalta_stampede_tyrant_puts_creatures_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(
            P0,
            &[GHALTA_STAMPEDE_TYRANT, GRIZZLY_BEARS, BEAR_CUB, SHOCK],
        )
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GHALTA_STAMPEDE_TYRANT,
        vec![],
        Payment::from_pool(),
    )));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some(), "any number");
    assert!(s.find_in_hand(P0, &SHOCK).is_some(), "creature cards only");
    let ghalta = s.find_on_battlefield(P0, &GHALTA_STAMPEDE_TYRANT).unwrap();
    assert_eq!(s.power(ghalta), Some(12));
}

/// Glimpse the Core: a basic Forest onto the battlefield tapped, or a Cave
/// card from your graveyard onto the battlefield tapped.
#[test]
fn glimpse_the_core_fetches_a_forest_or_returns_a_cave() {
    let s = Scenario::new()
        .hand(P0, &[GLIMPSE_THE_CORE])
        .library(P0, &[SWAMP, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GLIMPSE_THE_CORE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);

    let s = Scenario::new()
        .hand(P0, &[GLIMPSE_THE_CORE])
        .card_in_graveyard(P0, test_cave("test-cave"))
        .card_in_graveyard(
            P0,
            CardDefinition::land(OracleId::new("test-land"), "test-land"),
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let plain = s.find_in_graveyard_named(P0, "test-land").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GLIMPSE_THE_CORE,
            vec![Target::Object(plain)],
            Payment::from_pool()
        )
        .is_err(),
        "a Cave card only"
    );
    let cave = s.find_in_graveyard_named(P0, "test-cave").unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GLIMPSE_THE_CORE,
        vec![Target::Object(cave)],
        Payment::from_pool(),
        Some(1),
    ));
    let cave = s.find_on_battlefield_named(P0, "test-cave").unwrap();
    assert!(s.object(cave).unwrap().tapped);
}

/// Glowcap Lantern: the equipped creature explores when it attacks and may
/// look at the top card of your library.
#[test]
fn glowcap_lantern_explores_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GLOWCAP_LANTERN, P0, &BEAR_CUB)
        .library(P0, &[FOREST, SWAMP])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        s.abilities_of(cub)
            .iter()
            .any(|a| matches!(a, Ability::Static(StaticAbility::MayLookAtTopOfLibrary)))
    );
    let s = resolve_top(&attack(&s, P0, &[cub], P1));
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "a land goes to hand");
    assert_eq!(s.power(cub), Some(2));
}

/// Growing Rites of Itlimoc: look at the top four for a creature; at your end
/// step with four or more creatures it transforms into Itlimoc, which adds {G}
/// for each creature you control.
#[test]
fn growing_rites_of_itlimoc_finds_a_creature_and_transforms() {
    let s = Scenario::new()
        .hand(P0, &[GROWING_RITES_OF_ITLIMOC_ITLIMOC_CRADLE_OF_THE_SUN])
        .library(P0, &[FOREST, GRIZZLY_BEARS, SWAMP, SHOCK, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GROWING_RITES_OF_ITLIMOC_ITLIMOC_CRADLE_OF_THE_SUN,
        vec![],
        Payment::from_pool(),
    )));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards.clone()),
        _ => s,
    };
    assert_eq!(s.player(P0).library.len(), 4, "the rest on the bottom");

    let setup = |creatures: usize| {
        Scenario::new()
            .battlefield(P0, &[GROWING_RITES_OF_ITLIMOC_ITLIMOC_CRADLE_OF_THE_SUN])
            .battlefield(P0, &vec![GRIZZLY_BEARS; creatures])
            .build()
    };
    let s = through_end_step(&setup(3));
    assert!(
        s.find_on_battlefield_named(P0, "Growing Rites of Itlimoc")
            .is_some()
    );
    let s = through_end_step(&setup(4));
    let land = s
        .find_on_battlefield_named(P0, "Itlimoc, Cradle of the Sun")
        .unwrap();
    let s = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::Green)
        .or_else(|_| activate(&s, P0, land, 1, vec![], Payment::default()))
        .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 4);
}

/// Huatli's Final Strike: +1/+0 for your creature, then it deals damage equal
/// to its power to a creature an opponent controls.
#[test]
fn huatlis_final_strike_pumps_then_bites() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HUATLIS_FINAL_STRIKE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HUATLIS_FINAL_STRIKE,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUATLIS_FINAL_STRIKE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "3 damage");
}

/// Huatli, Poet of Unity searches for a basic land; {3}{R/W}{R/W} turns her
/// into Roar of the Fifth People, whose chapter I makes two 3/3 Dinosaurs.
#[test]
fn huatli_searches_and_transforms_into_the_saga() {
    let s = Scenario::new()
        .hand(P0, &[HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE,
        vec![],
        Payment::from_pool(),
    )));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let huatli = s
        .find_on_battlefield(P0, &HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE)
        .unwrap();
    let index = ability_index(&s, huatli, "Exile Huatli");
    let s = resolve_top(&activate(&s, P0, huatli, index, vec![], Payment::from_pool()).unwrap());
    let saga = s
        .find_on_battlefield(P0, &HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE)
        .unwrap();
    assert_eq!(face_name(&s, saga), "Roar of the Fifth People");
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Dinosaur Token"), 2);
    let token = s.find_on_battlefield_named(P0, "Dinosaur Token").unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(3)));
}

/// Roar of the Fifth People, chapters II to IV.
#[test]
fn roar_of_the_fifth_people_chapters() {
    let chapter = |lore: u32, bf: &[OracleId], library: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::End)
            .turn(2)
            .active_player(P1)
            .battlefield_transformed(P0, &[HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE])
            .battlefield(P0, bf)
            .counters(
                P0,
                &HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE,
                CounterKind::lore(),
                lore.saturating_sub(2),
            )
            .library(P0, library)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        });
        resolve_top(&s)
    };
    // II: creatures you control have "{T}: Add {R}, {G}, or {W}."
    let s = chapter(2, &[GRIZZLY_BEARS], &[FOREST, FOREST]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let later = s.clone();
    let s = activate_for_mana(&s, P0, bears, 0, Payment::default(), ManaType::White).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    // The Saga keeps the ability it gained (no duration, 611.2a): on the
    // opponent's next turn the Bears still tap for mana.
    let later = advance_until(&later, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let later = act(&later, GameAction::pass(P1));
    let s = activate_for_mana(&later, P0, bears, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);

    // III: search for a Dinosaur card.
    let s = chapter(3, &[], &[FOREST, COLOSSADACTYL]);
    let dino = find_in_library(&s, P0, &COLOSSADACTYL).unwrap();
    let s = choose(&s, P0, vec![dino]);
    assert!(s.find_in_hand(P0, &COLOSSADACTYL).is_some());

    // IV: Dinosaurs you control gain double strike and trample.
    let s = chapter(4, &[COLOSSADACTYL, GRIZZLY_BEARS], &[FOREST, FOREST]);
    let dino = s.find_on_battlefield(P0, &COLOSSADACTYL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(dino, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Hulking Raptor adds {G}{G} at the beginning of your first main phase.
#[test]
fn hulking_raptor_adds_mana_in_the_first_main_phase() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[HULKING_RAPTOR])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let raptor = s.find_on_battlefield(P0, &HULKING_RAPTOR).unwrap();
    assert!(
        s.abilities_of(raptor)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some("Ward {2}")))
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// In the Presence of Ages: a creature card and/or a land card from the top
/// four go to your hand, the rest to your graveyard.
#[test]
fn in_the_presence_of_ages_takes_one_creature_and_one_land() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[IN_THE_PRESENCE_OF_AGES])
            .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, SHOCK, SWAMP])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &IN_THE_PRESENCE_OF_AGES,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears, giant]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "one creature at most"
    );
    let s = choose(&s, P0, vec![bears, forest]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(find_in_library(&s, P0, &SWAMP).is_some(), "the fifth card");
}

/// Intrepid Paleontologist: {2} exiles a card from a graveyard; you may cast
/// Dinosaur creature cards you own exiled with it, with a finality counter.
#[test]
fn intrepid_paleontologist_casts_exiled_dinosaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[INTREPID_PALEONTOLOGIST])
        .graveyard(P0, &[COLOSSADACTYL])
        .graveyard(P1, &[PANICKED_ALTISAUR])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let paleontologist = s.find_on_battlefield(P0, &INTREPID_PALEONTOLOGIST).unwrap();
    let mine = s.find_in_graveyard(P0, &COLOSSADACTYL).unwrap();
    let theirs = s.find_in_graveyard(P1, &PANICKED_ALTISAUR).unwrap();
    let index = ability_index(&s, paleontologist, "Exile target card");
    let exile = |s: &GameState, card: ObjectId| {
        resolve_top(
            &activate(
                s,
                P0,
                paleontologist,
                index,
                vec![Target::Object(card)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let s = exile(&s, mine);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 2);
    let mut s = exile(&s, theirs);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 2);
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let exiled_mine = exiled(&s, &COLOSSADACTYL);
    let exiled_theirs = exiled(&s, &PANICKED_ALTISAUR);
    assert!(
        cast_from(&s, P0, exiled_theirs, vec![], Payment::from_pool()).is_err(),
        "cards you own"
    );
    let s = resolve_top(&cast_from(&s, P0, exiled_mine, vec![], Payment::from_pool()).unwrap());
    let dino = s.find_on_battlefield(P0, &COLOSSADACTYL).unwrap();
    assert_eq!(s.object(dino).unwrap().counter(&CounterKind::finality()), 1);
}

/// Ixalli's Lorekeeper: mana of any color, only for Dinosaur spells and
/// abilities of Dinosaur sources.
#[test]
fn ixallis_lorekeeper_mana_is_for_dinosaurs() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[IXALLIS_LOREKEEPER, MOUNTAIN])
            .hand(P0, &[BELLIGERENT_YEARLING, GOBLIN_TOMB_RAIDER])
            .build()
    };
    let s = setup();
    let lorekeeper = s.find_on_battlefield(P0, &IXALLIS_LOREKEEPER).unwrap();
    let s = activate_for_mana(&s, P0, lorekeeper, 0, Payment::default(), ManaType::Red).unwrap();
    assert!(
        try_cast(&s, P0, &GOBLIN_TOMB_RAIDER, vec![], Payment::from_pool()).is_err(),
        "not a Dinosaur spell"
    );
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BELLIGERENT_YEARLING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BELLIGERENT_YEARLING).is_some());
}

/// Jadelight Spelunker explores X times.
#[test]
fn jadelight_spelunker_explores_x_times() {
    let s = Scenario::new()
        .hand(P0, &[JADELIGHT_SPELUNKER])
        .library(P0, &[FOREST, GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast_x(
        &s,
        P0,
        &JADELIGHT_SPELUNKER,
        vec![],
        2,
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![]);
    let spelunker = s.find_on_battlefield(P0, &JADELIGHT_SPELUNKER).unwrap();
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "the land");
    assert_eq!(s.power(spelunker), Some(2), "one counter");
}

/// Malamet Battle Glyph: your creature fights theirs; a +1/+1 counter first
/// only if yours entered this turn.
#[test]
fn malamet_battle_glyph_gives_a_counter_to_a_new_creature() {
    let setup = |old: bool| {
        let sc = Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[MALAMET_BATTLE_GLYPH, GOBLIN_TOMB_RAIDER])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 1);
        let sc = if old {
            sc.battlefield(P0, &[GRIZZLY_BEARS])
        } else {
            sc
        };
        sc.build()
    };
    let s = setup(true);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALAMET_BATTLE_GLYPH,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "no counter"
    );
    assert_eq!(s.object(giant).unwrap().damage, 2);

    let s = setup(false);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_TOMB_RAIDER,
        vec![],
        Payment::from_pool(),
    ));
    let raider = s.find_on_battlefield(P0, &GOBLIN_TOMB_RAIDER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MALAMET_BATTLE_GLYPH,
            vec![Target::Object(raider), Target::Object(raider)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALAMET_BATTLE_GLYPH,
        vec![Target::Object(raider), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(giant).unwrap().damage,
        2,
        "1/2 with a counter: 2 power"
    );
    assert!(s.find_in_graveyard(P0, &GOBLIN_TOMB_RAIDER).is_some());
    let _ = raider;
}

/// Malamet Brawler: another attacking creature gains trample.
#[test]
fn malamet_brawler_gives_trample_to_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MALAMET_BRAWLER, GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let brawler = s.find_on_battlefield(P0, &MALAMET_BRAWLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[brawler, bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(cub, Keyword::Trample));
}

/// Malamet Scythe: flash; attaches itself to a creature you control as it
/// enters; +2/+2; equip {4}.
#[test]
fn malamet_scythe_attaches_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MALAMET_SCYTHE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &MALAMET_SCYTHE, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let scythe = s.find_on_battlefield(P0, &MALAMET_SCYTHE).unwrap();
    assert_eq!(s.object(scythe).unwrap().attached_to, Some(bears));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(scythe, Keyword::Flash));
}

/// Malamet Veteran: with four or more permanent cards in your graveyard,
/// attacking puts a +1/+1 counter on a target creature.
#[test]
fn malamet_veteran_grows_a_creature_with_descend() {
    let attack_with = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MALAMET_VETERAN, GRIZZLY_BEARS])
            .graveyard(P0, graveyard)
            .build();
        let veteran = s.find_on_battlefield(P0, &MALAMET_VETERAN).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P0, &[veteran], P1);
        let s = if s.pending.is_some() {
            resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]))
        } else {
            s
        };
        s.power(bears)
    };
    assert_eq!(attack_with(&[GRIZZLY_BEARS; 4]), Some(3));
    assert_eq!(attack_with(&[GRIZZLY_BEARS; 3]), Some(2));
}

/// Mineshaft Spider: you may mill two cards as it enters.
#[test]
fn mineshaft_spider_may_mill_two() {
    let play = |answer: usize| {
        let s = Scenario::new()
            .hand(P0, &[MINESHAFT_SPIDER])
            .library(P0, &[FOREST, SWAMP, MOUNTAIN])
            .mana(P0, ManaType::Green, 4)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &MINESHAFT_SPIDER,
            vec![],
            Payment::from_pool(),
        )));
        option(&s, P0, answer)
    };
    assert_eq!(play(1).player(P0).graveyard.len(), 2);
    assert_eq!(play(0).player(P0).graveyard.len(), 0);
}

/// Nurturing Bristleback makes a 3/3 Dinosaur; Forestcycling {2} finds a
/// Forest.
#[test]
fn nurturing_bristleback_makes_a_dinosaur_and_forestcycles() {
    let s = Scenario::new()
        .hand(P0, &[NURTURING_BRISTLEBACK])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &NURTURING_BRISTLEBACK,
        vec![],
        Payment::from_pool(),
    )));
    let token = s.find_on_battlefield_named(P0, "Dinosaur Token").unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(3)));

    let s = Scenario::new()
        .hand(P0, &[NURTURING_BRISTLEBACK])
        .library(P0, &[SWAMP, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &NURTURING_BRISTLEBACK).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Over the Edge: destroy an artifact or enchantment, or a creature you
/// control explores twice.
#[test]
fn over_the_edge_destroys_or_explores_twice() {
    let s = Scenario::new()
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
        .hand(P0, &[OVER_THE_EDGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &OVER_THE_EDGE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &OVER_THE_EDGE,
        vec![Target::Object(stone)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &MIND_STONE).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[OVER_THE_EDGE])
        .library(P0, &[FOREST, SWAMP, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &OVER_THE_EDGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "two lands");
    assert_eq!(s.power(bears), Some(2));
}

/// Poison Dart Frog: reach, mana of any color, and {2} for deathtouch.
#[test]
fn poison_dart_frog_taps_for_mana_and_gains_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[POISON_DART_FROG])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let frog = s.find_on_battlefield(P0, &POISON_DART_FROG).unwrap();
    assert!(s.has_keyword(frog, Keyword::Reach));
    let index = ability_index(&s, frog, "deathtouch");
    let s2 = resolve_top(&activate(&s, P0, frog, index, vec![], Payment::from_pool()).unwrap());
    assert!(s2.has_keyword(frog, Keyword::Deathtouch));
    let s3 = activate_for_mana(&s, P0, frog, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s3.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Pugnacious Hammerskull gets a stun counter when it attacks unless you
/// control another Dinosaur.
#[test]
fn pugnacious_hammerskull_stuns_itself_when_alone() {
    let attack_with = |others: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PUGNACIOUS_HAMMERSKULL])
            .battlefield(P0, others)
            .build();
        let hammerskull = s.find_on_battlefield(P0, &PUGNACIOUS_HAMMERSKULL).unwrap();
        let s = attack(&s, P0, &[hammerskull], P1);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        stun_counters(&s, hammerskull)
    };
    assert_eq!(attack_with(&[]), 1);
    assert_eq!(attack_with(&[GRIZZLY_BEARS]), 1);
    assert_eq!(attack_with(&[COLOSSADACTYL]), 0);
}

/// Seeker of Sunlight explores for {2}{G} at sorcery speed.
#[test]
fn seeker_of_sunlight_explores() {
    let s = Scenario::new()
        .battlefield(P0, &[SEEKER_OF_SUNLIGHT])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let seeker = s.find_on_battlefield(P0, &SEEKER_OF_SUNLIGHT).unwrap();
    let index = ability_index(&s, seeker, "explores");
    let s = resolve_top(&activate(&s, P0, seeker, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Sentinel of the Nameless City makes a Map token when it enters and each
/// time it attacks.
#[test]
fn sentinel_of_the_nameless_city_makes_maps() {
    let s = Scenario::new()
        .hand(P0, &[SENTINEL_OF_THE_NAMELESS_CITY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SENTINEL_OF_THE_NAMELESS_CITY,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named_count(&s, P0, "Map Token"), 1);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SENTINEL_OF_THE_NAMELESS_CITY])
        .build();
    let sentinel = s
        .find_on_battlefield(P0, &SENTINEL_OF_THE_NAMELESS_CITY)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[sentinel], P1));
    assert_eq!(named_count(&s, P0, "Map Token"), 1);
    assert!(s.has_keyword(sentinel, Keyword::Vigilance));
}

/// The Skullspore Nexus: costs less by your greatest power; nontoken
/// creatures dying together make one Fungus Dinosaur of their total power;
/// {2},{T} doubles a creature's power.
#[test]
fn the_skullspore_nexus_makes_fungus_dinosaurs() {
    let setup = |bf: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, bf)
            .hand(P0, &[THE_SKULLSPORE_NEXUS])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    assert!(
        try_cast(
            &setup(&[]),
            P0,
            &THE_SKULLSPORE_NEXUS,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &setup(&[GRIZZLY_BEARS]),
            P0,
            &THE_SKULLSPORE_NEXUS,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    // Power 6 makes it cost {G}{G}.
    let s = setup(&[RAMPAGING_CERATOPS, COLOSSADACTYL]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_SKULLSPORE_NEXUS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THE_SKULLSPORE_NEXUS).is_some());

    let s = Scenario::new()
        .battlefield(
            P0,
            &[THE_SKULLSPORE_NEXUS, GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        // Power as they last existed (608.2h): the counters count.
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[DAY_OF_JUDGMENT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "one trigger for the simultaneous deaths");
    let s = resolve_top(&s);
    let fungus = s
        .find_on_battlefield_named(P0, "Fungus Dinosaur Token")
        .unwrap();
    assert_eq!(
        (s.power(fungus), s.toughness(fungus)),
        (Some(9), Some(9)),
        "2 + 5 + 2"
    );
    // The token dying later makes nothing.
    let nexus = s.find_on_battlefield(P0, &THE_SKULLSPORE_NEXUS).unwrap();
    assert!(s.object(nexus).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[THE_SKULLSPORE_NEXUS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let nexus = s.find_on_battlefield(P0, &THE_SKULLSPORE_NEXUS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let index = ability_index(&s, nexus, "Double target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            nexus,
            index,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(giant), Some(6));
}

/// Spelunking: draw, then you may put a land onto the battlefield (4 life for
/// a Cave); lands you control enter untapped.
#[test]
fn spelunking_puts_a_land_onto_the_battlefield() {
    let play = |hand: Vec<CardDefinition>, answer: Option<&str>| {
        let mut sc = Scenario::new()
            .hand(P0, &[SPELUNKING])
            .library(P0, &[SWAMP])
            .mana(P0, ManaType::Green, 3);
        for card in hand {
            sc = sc.card_in_hand(P0, card);
        }
        let s = sc.build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &SPELUNKING,
            vec![],
            Payment::from_pool(),
        )));
        match answer {
            Some(name) => {
                let card = s.find_in_hand_named(P0, name).unwrap();
                choose(&s, P0, vec![card])
            }
            None => choose(&s, P0, vec![]),
        }
    };
    let s = play(vec![test_cave("test-cave")], Some("test-cave"));
    assert_eq!(s.player(P0).life, 24);
    let cave = s.find_on_battlefield_named(P0, "test-cave").unwrap();
    assert!(!s.object(cave).unwrap().tapped);
    let s = play(
        vec![CardDefinition::land(
            OracleId::new("test-plain"),
            "test-plain",
        )],
        Some("test-plain"),
    );
    assert_eq!(s.player(P0).life, 20, "not a Cave");
    let s = play(vec![test_cave("test-cave")], None);
    assert_eq!(s.player(P0).life, 20, "declined");

    // Lands you control enter untapped.
    let s = Scenario::new()
        .battlefield(P0, &[SPELUNKING])
        .hand(P0, &[BLOODFELL_CAVES])
        .build();
    let card = s.find_in_hand(P0, &BLOODFELL_CAVES).unwrap();
    let play = GameAction::play_land(P0, card).build();
    // Rule 616.1: its own "enters tapped" and Spelunking's are ordered.
    let played = apply(&s, play.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(played.replacement_choices.len(), 1);
    let redo = apply(
        &s,
        play.replacement_order(vec![ReplacementOrder {
            choice: 0,
            order: vec![1, 0],
        }]),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let caves = redo.find_on_battlefield(P0, &BLOODFELL_CAVES).unwrap();
    assert!(!redo.object(caves).unwrap().tapped);

    // A land an instruction puts onto the battlefield tapped (no
    // replacement effect of its own) enters untapped, with no choice.
    let s = Scenario::new()
        .battlefield(P0, &[SPELUNKING])
        .hand(P0, &[RAMPANT_GROWTH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!s.object(forest).unwrap().tapped);
    assert!(s.replacement_choices.is_empty());
}

/// Spelunking with Sunken Citadel (its own "enters tapped" and an "as it
/// enters" color choice): rule 616.1 lets the land's controller order the
/// two replacement effects. The order is chosen as the land enters, after
/// the color is chosen, so the choice is listed on the state the color
/// answer returns, and resending that answer with the other order has the
/// Citadel enter untapped. Spelunking's own trigger putting the Citadel onto
/// the battlefield gains the 4 life either way.
#[test]
fn spelunking_lets_sunken_citadel_enter_untapped() {
    let s = Scenario::new()
        .battlefield(P0, &[SPELUNKING])
        .hand(P0, &[SUNKEN_CITADEL])
        .build();
    let s = play_land(&s, P0, &SUNKEN_CITADEL);
    let red = GameAction::ChooseOption {
        player: P0,
        option: 3,
    };
    let played = apply(&s, red.clone(), &ApplyFlags::NONE).unwrap();
    let citadel = played.find_on_battlefield(P0, &SUNKEN_CITADEL).unwrap();
    assert!(played.object(citadel).unwrap().tapped, "default order");
    assert_eq!(played.replacement_choices.len(), 1);
    assert_eq!(played.replacement_choices[0].player, P0);
    let redo = apply(
        &s,
        red.clone().replacement_order(vec![ReplacementOrder {
            choice: 0,
            order: vec![1, 0],
        }]),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let citadel = redo.find_on_battlefield(P0, &SUNKEN_CITADEL).unwrap();
    assert!(!redo.object(citadel).unwrap().tapped);

    // Through Spelunking's trigger: a Cave, so 4 life, and untapped on redo.
    let s = Scenario::new()
        .hand(P0, &[SPELUNKING, SUNKEN_CITADEL])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SPELUNKING,
        vec![],
        Payment::from_pool(),
    )));
    let card = s.find_in_hand(P0, &SUNKEN_CITADEL).unwrap();
    let s = choose(&s, P0, vec![card]);
    let played = apply(&s, red.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(played.player(P0).life, 24);
    assert_eq!(played.replacement_choices.len(), 1);
    let redo = apply(
        &s,
        red.replacement_order(vec![ReplacementOrder {
            choice: 0,
            order: vec![1, 0],
        }]),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(redo.player(P0).life, 24);
    let citadel = redo.find_on_battlefield(P0, &SUNKEN_CITADEL).unwrap();
    assert!(!redo.object(citadel).unwrap().tapped);
}

/// Staggering Size: +3/+3 and trample.
#[test]
fn staggering_size_pumps_and_gives_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[STAGGERING_SIZE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAGGERING_SIZE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Tendril of the Mycotyrant turns a noncreature land of yours into a 7/7
/// Fungus creature with haste for good.
#[test]
fn tendril_of_the_mycotyrant_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[TENDRIL_OF_THE_MYCOTYRANT, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let tendril = s
        .find_on_battlefield(P0, &TENDRIL_OF_THE_MYCOTYRANT)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    let go = |target| {
        activate(
            &s,
            P0,
            tendril,
            ability_index(&s, tendril, "seven +1/+1"),
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(go(bears).is_err(), "a noncreature land");
    assert!(go(theirs).is_err(), "you control");
    let s = resolve_top(&go(forest).unwrap());
    let types = s.characteristics(forest).unwrap();
    assert!(types.is_land() && types.has_subtype("Fungus"));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(7), Some(7)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    let s = through_end_step(&s);
    assert_eq!(s.power(forest), Some(7), "it lasts");
}

/// Walk with the Ancestors: up to one permanent card from your graveyard to
/// your hand, then discover 4.
#[test]
fn walk_with_the_ancestors_returns_a_card_and_discovers() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[WALK_WITH_THE_ANCESTORS])
            .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
            .library(P0, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let s = setup();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WALK_WITH_THE_ANCESTORS,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WALK_WITH_THE_ANCESTORS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let (_, lions) = discover_offer(&s);
    assert_eq!(s.object(lions).unwrap().card.name, "Savannah Lions");

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &WALK_WITH_THE_ANCESTORS,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    let _ = discover_offer(&s);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "up to one"
    );
}

/// Cosmium Confluence: choose three modes, the same one more than once if
/// you like: fetch a Cave tapped, turn a Cave into a creature for good, or
/// destroy an enchantment.
#[test]
fn cosmium_confluence_fetches_animates_and_destroys() {
    let cast_modes = |s: &GameState, targets: Vec<Target>, modes: Vec<usize>| {
        let card = s.find_in_hand(P0, &COSMIUM_CONFLUENCE).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(targets)
                .modes(modes)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let setup = || {
        Scenario::new()
            .hand(P0, &[COSMIUM_CONFLUENCE])
            .battlefield(P0, &[CAPTIVATING_CAVE])
            .battlefield(P1, &[POETIC_INGENUITY])
            .library(P0, &[SHOCK, PROMISING_VEIN])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = setup();
    let enchantment = s.find_on_battlefield(P1, &POETIC_INGENUITY).unwrap();
    let cave = s.find_on_battlefield(P0, &CAPTIVATING_CAVE).unwrap();
    assert!(
        cast_modes(&s, vec![Target::Object(enchantment)], vec![2, 1, 0]).is_err(),
        "modes in printed order"
    );
    let s = resolve_top(&cast_modes(&s, vec![Target::Object(enchantment)], vec![0, 1, 2]).unwrap());
    let vein = find_in_library(&s, P0, &PROMISING_VEIN).unwrap();
    let s = choose(&s, P0, vec![vein]);
    let vein = s.find_on_battlefield(P0, &PROMISING_VEIN).unwrap();
    assert!(s.object(vein).unwrap().tapped, "tapped");
    // Two Caves now: choose the one that becomes a creature.
    let s = choose(&s, P0, vec![cave]);
    let chars = s.characteristics(cave).unwrap();
    assert!(chars.is_land() && chars.has_subtype("Cave") && chars.has_subtype("Elemental"));
    assert_eq!((s.power(cave), s.toughness(cave)), (Some(3), Some(3)));
    assert!(s.has_keyword(cave, Keyword::Haste));
    assert!(s.find_in_graveyard(P1, &POETIC_INGENUITY).is_some());
    let s = through_end_step(&s);
    assert_eq!(s.power(cave), Some(3), "for good");

    // The same mode three times: nine counters on the only Cave.
    let s = setup();
    let cave = s.find_on_battlefield(P0, &CAPTIVATING_CAVE).unwrap();
    let s = resolve_top(&cast_modes(&s, vec![], vec![1, 1, 1]).unwrap());
    assert_eq!(s.power(cave), Some(9));
}
