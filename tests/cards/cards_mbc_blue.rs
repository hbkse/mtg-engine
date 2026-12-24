//! Behaviour tests for the blue Mystery Booster Commander (MBC) cards: each
//! test plays the card and checks the result against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The tokens `p` controls with this name.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

#[test]
fn dyfed_makes_powerstones_untaps_x_artifacts_and_finds_one() {
    let s = Scenario::new()
        .battlefield(P0, &[DYFED_THE_GUIDING_HAND])
        .battlefield_tapped(P0, &[MANALITH, ORNITHOPTER])
        .battlefield_tapped(P1, &[BONESPLITTER])
        .counters(P0, &DYFED_THE_GUIDING_HAND, CounterKind::Loyalty, 2)
        .library(P0, &[FOREST, SERRA_ANGEL, CHROMATIC_STAR])
        .build();
    let dyfed = bf(&s, P0, &DYFED_THE_GUIDING_HAND);
    let one =
        resolve_top(&use_ability(&s, P0, &DYFED_THE_GUIDING_HAND, "Powerstone", vec![]).unwrap());
    let stones = tokens(&one, P0, "Powerstone");
    assert_eq!(stones.len(), 2);
    assert!(stones.iter().all(|t| one.object(*t).unwrap().tapped));

    let i = ability_index(&s, dyfed, "Untap X");
    let (lith, topter) = (bf(&s, P0, &MANALITH), bf(&s, P0, &ORNITHOPTER));
    let two = vec![
        Target::Object(lith),
        Target::Object(bf(&s, P1, &BONESPLITTER)),
    ];
    assert!(activate_x(&s, P0, dyfed, i, two.clone(), Payment::default(), 3).is_err());
    let x = resolve_top(&activate_x(&s, P0, dyfed, i, two, Payment::default(), 2).unwrap());
    assert_eq!(x.object(dyfed).unwrap().counter(&CounterKind::Loyalty), 4);
    assert!(!x.object(lith).unwrap().tapped);
    assert!(x.object(topter).unwrap().tapped);

    let s = resolve_top(&use_ability(&s, P0, &DYFED_THE_GUIDING_HAND, "Search", vec![]).unwrap());
    let star = find_in_library(&s, P0, &CHROMATIC_STAR).unwrap();
    let s = choose(&s, P0, vec![star]);
    assert!(s.find_on_battlefield(P0, &CHROMATIC_STAR).is_some());
}

#[test]
fn flitwing_may_turn_your_tokens_into_clues() {
    // "If you would create one or more tokens, you may create that many Clue
    // tokens instead."
    let s = Scenario::new()
        .battlefield(P0, &[FLITWING_LYEV_DETECTIVE])
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let clues = option(&s, P0, 1);
    assert!(clues.pending.is_none(), "the Clues don't ask again");
    assert_eq!(tokens(&clues, P0, "Clue").len(), 2);
    assert!(tokens(&clues, P0, "Soldier").is_empty());
    let soldiers = option(&s, P0, 0);
    assert_eq!(tokens(&soldiers, P0, "Soldier").len(), 2);
    assert!(tokens(&soldiers, P0, "Clue").is_empty());
}

#[test]
fn grandmother_goby_turns_your_noncreature_spells_into_merfolk() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[GRANDMOTHER_GOBY])
            .hand(P0, &[DIVINATION, GRIZZLY_BEARS])
            .hand(P1, &[COUNTERSPELL])
            .mana(P0, ManaType::Blue, 5)
            .mana(P0, ManaType::Green, 1)
            .mana(P1, ManaType::Blue, 2)
            .unknown_library(P0, 5)
            .build()
    };
    let s = base();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a creature spell");
    let s = resolve_top(&s);
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &DIVINATION).is_some());
    assert_eq!(s.player(P0).library.len(), 5, "countered");
    let fish = tokens(&s, P0, "Merfolk");
    assert_eq!(fish.len(), 3);
    assert_eq!(pt(&s, fish[0]), (1, 1));

    // Countered in response: still that many tokens.
    let s = cast(&base(), P0, &DIVINATION, vec![], Payment::from_pool());
    let spell = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![spell],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DIVINATION).is_some());
    let s = resolve_stack(&s);
    assert_eq!(tokens(&s, P0, "Merfolk").len(), 3);
}

#[test]
fn gustha_draws_three_and_puts_two_back_on_their_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GUSTHA_EBBASDOTTER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, FOREST])
        .library(P0, &[ISLAND, SWAMP, PLAINS, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let gustha = bf(&s, P0, &GUSTHA_EBBASDOTTER);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(gustha)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from red"
    );
    let face = || vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, face(), Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 5);
    let (forest, island) = (
        s.find_in_hand(P0, &FOREST).unwrap(),
        s.find_in_hand(P0, &ISLAND).unwrap(),
    );
    let mut s = choose(&s, P0, vec![forest, island]);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![forest, island]);
    }
    let names: Vec<_> = s.player(P0).library[..2]
        .iter()
        .map(|c| s.object(*c).unwrap().card.oracle_id.clone().unwrap())
        .collect();
    assert_eq!(names, vec![FOREST, ISLAND]);
    let s = resolve_stack(&s);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &LIGHTNING_BOLT, face(), Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "only the first spell");

    // On your own turn: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[GUSTHA_EBBASDOTTER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert_eq!(
        cast(&s, P0, &LIGHTNING_BOLT, face(), Payment::from_pool())
            .stack
            .len(),
        1
    );
}

#[test]
fn sash_and_waistcoat_let_any_player_manifest_and_face_down_attackers_through() {
    let s = Scenario::new()
        .battlefield(P0, &[SASH_AND_WAISTCOAT_UNMEN, GRIZZLY_BEARS])
        .battlefield(P1, &[GIANT_SPIDER])
        .library(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .library(P1, &[MOUNTAIN, HILL_GIANT])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sash = bf(&s, P0, &SASH_AND_WAISTCOAT_UNMEN);
    let i = ability_index(&s, sash, "Manifest");
    let s = resolve_top(&activate(&s, P0, sash, i, vec![], Payment::from_pool()).unwrap());
    let down = s.permanents().find(|o| o.face_down).unwrap().id;
    assert_eq!(s.object(down).unwrap().controller, P0);
    assert_eq!(pt(&s, down), (2, 2));
    // P0's next turn: the face-down creature and the Bears attack.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = attack(&s, P0, &[down, bears], P1);
    assert_eq!(s.stack.len(), 1, "only for the face-down one");
    let s = to_declare_blockers(&resolve_top(&s));
    assert!(try_declare_blocks(&s, P1, &[(spider, down)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(spider, bears)]).is_ok());

    // The opponent, on their own turn, manifests from their own library.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SASH_AND_WAISTCOAT_UNMEN])
        .library(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let sash = bf(&s, P0, &SASH_AND_WAISTCOAT_UNMEN);
    let yours = act(&s, GameAction::pass(P1));
    assert!(
        activate(&yours, P0, sash, i, vec![], Payment::from_pool()).is_err(),
        "only as a sorcery"
    );
    let s = resolve_top(&activate(&s, P1, sash, i, vec![], Payment::from_pool()).unwrap());
    let down = s.permanents().find(|o| o.face_down).unwrap();
    assert_eq!((down.controller, down.owner), (P1, P1));
    assert!(s.player(P1).library.is_empty());
}

#[test]
fn sash_and_waistcoat_ignore_a_face_down_creature_attacking_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SASH_AND_WAISTCOAT_UNMEN])
        .library(P1, &[HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let sash = bf(&s, P0, &SASH_AND_WAISTCOAT_UNMEN);
    let i = ability_index(&s, sash, "Manifest");
    let s = resolve_top(&activate(&s, P1, sash, i, vec![], Payment::from_pool()).unwrap());
    let down = s.permanents().find(|o| o.face_down).unwrap().id;
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[down], P0);
    assert!(s.stack.is_empty());
}

#[test]
fn tolabow_makes_an_otter_for_an_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[TOLABOW_LOCH_RASCAL])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let otters = tokens(&s, P0, "Otter");
    assert_eq!(otters.len(), 1);
    assert_eq!(pt(&s, otters[0]), (1, 1));
}
