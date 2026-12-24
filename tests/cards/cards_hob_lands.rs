//! Behaviour tests for the nonbasic lands of The Hobbit (HOB): each test
//! plays, taps or activates the land and checks the result against its
//! oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The pending search's candidates.
fn search_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// The five tapped duals ("This land enters tapped. {T}: Add {A} or {B}.
/// {2}{A}{B}, {T}, Sacrifice this land: Put two +1/+1 counters on target
/// [type] you control. Activate only as a sorcery."): each enters tapped,
/// taps for either color, and puts two counters only on its creature type.
#[test]
fn hob_tapped_duals_counter_their_creature_type() {
    let lands = [
        (
            ELVENKINGS_HALLS,
            [ManaType::Green, ManaType::Blue],
            LLANOWAR_ELVES,
        ),
        (
            GOBLIN_TOWN,
            [ManaType::Black, ManaType::Red],
            FRENZIED_GOBLIN,
        ),
        (
            IRON_HILLS,
            [ManaType::Red, ManaType::White],
            DWARVEN_PROVISIONER,
        ),
        (
            LAKE_TOWN,
            [ManaType::White, ManaType::Blue],
            LAKE_TOWN_LOOKOUT,
        ),
        (MIRKWOOD, [ManaType::Black, ManaType::Green], BEAR_CUB),
    ];
    for (land, colors, kin) in &lands {
        let (land, kin) = (land.clone(), kin.clone());
        let colors = *colors;
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped, "{land}: enters tapped");
        let choices = s.mana_choices(id, 1);
        for c in colors {
            assert!(choices.contains(&c), "{land}: taps for {c:?}");
        }
        let s = Scenario::new()
            .battlefield(P0, &[land.clone(), kin.clone(), SERRA_ANGEL])
            .mana(P0, colors[0], 2)
            .mana(P0, colors[1], 2)
            .build();
        let id = s.find_on_battlefield(P0, &land).unwrap();
        let kin_id = s.find_on_battlefield(P0, &kin).unwrap();
        let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
        assert!(
            activate(
                &s,
                P0,
                id,
                2,
                vec![Target::Object(angel)],
                Payment::from_pool()
            )
            .is_err(),
            "{land}: an Angel isn't its type"
        );
        let s = resolve_top(
            &activate(
                &s,
                P0,
                id,
                2,
                vec![Target::Object(kin_id)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(plus_counters(&s, kin_id), 2, "{land}");
        assert!(
            s.find_on_battlefield(P0, &land).is_none(),
            "{land}: sacrificed"
        );
    }
    // Activate only as a sorcery.
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[IRON_HILLS, DWARVEN_PROVISIONER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let hills = s.find_on_battlefield(P0, &IRON_HILLS).unwrap();
    let dwarf = s.find_on_battlefield(P0, &DWARVEN_PROVISIONER).unwrap();
    assert!(
        activate(
            &s,
            P0,
            hills,
            2,
            vec![Target::Object(dwarf)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Hobbit Hole: sacrifice it to fetch a basic land tapped; Halflingcycling
/// {4} finds a Halfling card.
#[test]
fn hobbit_hole_fetches_a_land_or_halflingcycles() {
    let s = Scenario::new()
        .battlefield(P0, &[HOBBIT_HOLE])
        .library(P0, &[BELLADONNA_TOOK, PLAINS])
        .build();
    let hole = s.find_on_battlefield(P0, &HOBBIT_HOLE).unwrap();
    let s = resolve_top(&activate(&s, P0, hole, 0, vec![], Payment::default()).unwrap());
    let candidates = search_candidates(&s);
    assert_eq!(candidates.len(), 1, "only the basic land");
    let s = choose(&s, P0, candidates);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(s.object(plains).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &HOBBIT_HOLE).is_none());

    let s = Scenario::new()
        .hand(P0, &[HOBBIT_HOLE])
        .library(P0, &[BELLADONNA_TOOK, PLAINS])
        .mana(P0, ManaType::White, 4)
        .build();
    let hole = s.find_in_hand(P0, &HOBBIT_HOLE).unwrap();
    let s = resolve_top(&activate(&s, P0, hole, 1, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &HOBBIT_HOLE).is_some(), "discarded");
    let candidates = search_candidates(&s);
    assert_eq!(candidates.len(), 1, "only the Halfling");
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &BELLADONNA_TOOK).is_some());
}

/// The Lonely Mountain: a Mountain that enters tapped unless you control an
/// Equipment; "{4}{R}, {T}: Create a 2/2 red Dwarf", {1} less for each
/// Equipment you control, as a sorcery.
#[test]
fn the_lonely_mountain_enters_and_makes_dwarves() {
    let s = Scenario::new().hand(P0, &[THE_LONELY_MOUNTAIN]).build();
    let s = play_land(&s, P0, &THE_LONELY_MOUNTAIN);
    let mountain = s.find_on_battlefield(P0, &THE_LONELY_MOUNTAIN).unwrap();
    assert!(s.object(mountain).unwrap().tapped);
    assert!(
        s.characteristics(mountain)
            .unwrap()
            .subtypes
            .contains(&"Mountain".to_string())
    );
    assert_eq!(
        s.abilities_of(mountain)[0],
        Ability::tap_for_mana(ManaType::Red)
    );

    let s = Scenario::new()
        .battlefield(P0, &[DWARVEN_SHORTSWORD])
        .hand(P0, &[THE_LONELY_MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = play_land(&s, P0, &THE_LONELY_MOUNTAIN);
    let mountain = s.find_on_battlefield(P0, &THE_LONELY_MOUNTAIN).unwrap();
    assert!(
        !s.object(mountain).unwrap().tapped,
        "you control an Equipment"
    );
    // {4}{R} less {1}: four mana is enough.
    let s = resolve_top(&activate(&s, P0, mountain, 2, vec![], Payment::from_pool()).unwrap());
    let dwarf = s.find_on_battlefield_named(P0, "Dwarf Token").unwrap();
    assert_eq!((s.power(dwarf), s.toughness(dwarf)), (Some(2), Some(2)));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Elven Passage: pay 1 life and sacrifice it to fetch a basic land tapped;
/// beholding an Elf untaps that land.
#[test]
fn elven_passage_fetches_and_untaps_with_an_elf() {
    let fetch = |behold: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[ELVEN_PASSAGE])
            .hand(P0, &[LLANOWAR_ELVES])
            .library(P0, &[FOREST])
            .build();
        let life = s.player(P0).life;
        let passage = s.find_on_battlefield(P0, &ELVEN_PASSAGE).unwrap();
        let elf = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
        let s = resolve_top(&activate(&s, P0, passage, 0, vec![], Payment::default()).unwrap());
        assert_eq!(s.player(P0).life, life - 1);
        let s = choose(&s, P0, search_candidates(&s));
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Behold { .. },
                ..
            })
        ));
        let s = choose(&s, P0, if behold { vec![elf] } else { vec![] });
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        s.object(forest).unwrap().tapped
    };
    assert!(!fetch(true), "beheld: untapped");
    assert!(fetch(false), "not beheld: tapped");
}
