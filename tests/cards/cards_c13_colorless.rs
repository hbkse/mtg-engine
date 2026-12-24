//! Behaviour tests for the artifacts and the land of Commander 2013 (c13).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn doom(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("doom".into()))
}

/// Eye of Doom: "When this artifact enters, each player chooses a nonland
/// permanent and puts a doom counter on it. {2}, {T}, Sacrifice this
/// artifact: Destroy each permanent with a doom counter on it." The active
/// player chooses first, untargeted, and the counters come together (the
/// rulings).
#[test]
fn eye_of_doom_marks_and_destroys() {
    let s = Scenario::new()
        .hand(P0, &[EYE_OF_DOOM])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[GLADECOVER_SCOUT, DARKSTEEL_COLOSSUS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let (scout, colossus) = (
        bf(&s, P1, &GLADECOVER_SCOUT),
        bf(&s, P1, &DARKSTEEL_COLOSSUS),
    );
    let forest = bf(&s, P0, &FOREST);
    let s = cast(&s, P0, &EYE_OF_DOOM, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected P0's choice, got {:?}", s.pending);
    };
    assert!(!candidates.contains(&forest));
    let eye = bf(&s, P0, &EYE_OF_DOOM);
    assert!(candidates.contains(&eye));
    // P0's hexproof choice stands; no counter until P1 has chosen.
    let s = choose(&s, P0, vec![scout]);
    assert_eq!(doom(&s, scout), 0);
    let both = choose(&s, P1, vec![scout]);
    assert_eq!(doom(&both, scout), 2);
    let s = choose(&s, P1, vec![colossus]);
    assert_eq!((doom(&s, scout), doom(&s, colossus)), (1, 1));
    let later = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let i = ability_index(&later, eye, "Destroy each");
    let s = activate(&later, P0, eye, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &EYE_OF_DOOM).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GLADECOVER_SCOUT).is_some());
    assert_eq!(
        doom(&s, colossus),
        1,
        "indestructible: it keeps its counter"
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Eye of Doom entering on the opponent's turn: they choose first (the first
/// ruling).
#[test]
fn eye_of_doom_asks_the_active_player_first() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[EYE_OF_DOOM])
        .battlefield(P0, &[VEDALKEN_ORRERY])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let (orrery, giant) = (bf(&s, P0, &VEDALKEN_ORRERY), bf(&s, P1, &HILL_GIANT));
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &EYE_OF_DOOM, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let s = choose(&s, P1, vec![orrery]);
    let s = choose(&s, P0, vec![giant]);
    assert_eq!((doom(&s, orrery), doom(&s, giant)), (1, 1));
}

/// Opal Palace: "{T}: Add {C}. {1}, {T}: Add one mana of any color in your
/// commander's color identity. If you spend this mana to cast your commander,
/// it enters with ..." Without a commander the second ability adds no mana
/// (the ruling), so none is spent on casting one: a creature enters as it is.
#[test]
fn opal_palace_adds_colorless_and_nothing_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[OPAL_PALACE])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let palace = bf(&s, P0, &OPAL_PALACE);
    let one = activate(&s, P0, palace, 0, vec![], Payment::default()).unwrap();
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let none = activate(&s, P0, palace, 1, vec![], Payment::from_pool()).unwrap();
    let left = &none.player(P0).mana_pool;
    assert_eq!((left.total(), left.get(ManaType::Green)), (1, 1));
    assert!(none.object(palace).unwrap().tapped);
    let s = resolve_top(&cast(
        &none,
        P0,
        &LLANOWAR_ELVES,
        vec![],
        Payment::from_pool(),
    ));
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(pt(&s, elves), (1, 1));
}

/// Surveyor's Scope: "{T}, Exile this artifact: Search your library for up to
/// X basic land cards, where X is the number of players who control at least
/// two more lands than you. Put those cards onto the battlefield, then
/// shuffle."
#[test]
fn surveyors_scope_finds_a_land_when_you_are_behind() {
    let start = |yours: usize, theirs: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[SURVEYORS_SCOPE])
            .battlefield(P0, &vec![FOREST; yours])
            .battlefield(P1, &vec![TAIGA; theirs])
            .library(P0, &[ISLAND, SWAMP, TAIGA])
            .build();
        let scope = bf(&s, P0, &SURVEYORS_SCOPE);
        let i = ability_index(&s, scope, "Search your library");
        let s = activate(&s, P0, scope, i, vec![], Payment::default()).unwrap();
        assert_eq!(exiled_owned_by(&s, P0).len(), 1, "a cost");
        resolve_top(&s)
    };
    let shuffled = |s: &GameState| {
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player: P0, .. }))
    };
    let s = start(1, 3);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let both = GameAction::ChooseObjects {
        player: P0,
        objects: vec![island, swamp],
    };
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![island]);
    assert!(!s.object(bf(&s, P0, &ISLAND)).unwrap().tapped);
    assert!(shuffled(&s));
    // One land behind isn't enough: you still search and shuffle (the first
    // ruling), finding nothing.
    let s = start(2, 3);
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![]),
        None => s,
    };
    assert!(shuffled(&s));
    assert_eq!(s.player(P0).library.len(), 3);
}
