//! Behaviour tests for the green cards of the Hobbit Eternal set
//! (HOC): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Necklace of Girion: "Whenever you cast a green spell and whenever a
/// Forest you control enters, put a +1/+1 counter on target creature you
/// control." Not for another player's, another color's or another land.
#[test]
fn necklace_of_girion_triggers_on_green_spells_and_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[NECKLACE_OF_GIRION, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, SOL_RING, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let other = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(other.stack.len(), 1, "a colorless spell");
    let green = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let green = if green.pending.is_some() {
        choose_targets(&green, P0, vec![Target::Object(bears)])
    } else {
        green
    };
    assert_eq!(green.stack.len(), 2);
    assert_eq!(plus_counters(&resolve_top(&green), bears), 1);

    let island = play_land(&s, P0, &ISLAND);
    assert!(island.stack.is_empty() && island.pending.is_none());
    let forest = play_land(&s, P0, &FOREST);
    let forest = if forest.pending.is_some() {
        choose_targets(&forest, P0, vec![Target::Object(bears)])
    } else {
        forest
    };
    assert_eq!(plus_counters(&resolve_top(&forest), bears), 1);
}

/// "Target creature you control": with none, the trigger is removed.
#[test]
fn necklace_of_girion_needs_a_creature_of_yours() {
    let s = Scenario::new()
        .battlefield(P0, &[NECKLACE_OF_GIRION])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

fn food() -> CardDefinition {
    let tokens = cards::tokens::all();
    let food = tokens.iter().find(|t| t.name == "Food Token");
    food.unwrap().clone()
}

/// Bilbo, Fellow Conspirator: as many Treasures as Foods, for you alone, and
/// twice as many with two of him (ruling).
#[test]
fn bilbo_pays_for_the_meal() {
    let feast = |to| {
        CardDefinition::sorcery(OracleId::new("test-feast"), "Test Feast", "{0}").spell(
            vec![],
            Effect::create_tokens_for(to, food(), Amount::Fixed(3)),
        )
    };
    let made = |bilbos: usize, to| {
        let mut scene = Scenario::new().card_in_hand(P0, feast(to));
        for _ in 0..bilbos {
            let mut card = registry::card(&BILBO_FELLOW_CONSPIRATOR).unwrap();
            card.supertypes.clear();
            scene = scene.permanent(P0, card);
        }
        let s = scene.build();
        let card = s.find_in_hand_named(P0, "Test Feast").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        ["Food", "Treasure"].map(|kind| {
            let filter = ObjectFilter::permanent().subtype(kind);
            s.objects_matching(&filter, P0, None).len()
        })
    };
    assert_eq!(made(1, PlayerRef::Controller), [3, 3]);
    assert_eq!(made(2, PlayerRef::Controller), [3, 6]);
    assert_eq!(made(1, PlayerRef::EachOpponent), [3, 0]);
}
