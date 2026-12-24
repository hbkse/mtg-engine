//! Behaviour tests for the green Mystery Booster Commander (MBC) cards: each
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
fn autumn_willow_adds_green_for_land_creatures() {
    let s = Scenario::new()
        .hand(P0, &[AUTUMN_WILLOW_HARMONY])
        .mana(P0, ManaType::Green, 5)
        .battlefield(P0, &[DRYAD_ARBOR, FOREST, LLANOWAR_ELVES])
        .build();
    let s = resolve_stack(&play(&s, P0, &AUTUMN_WILLOW_HARMONY, vec![]));
    let dryad = tokens(&s, P0, "Forest Dryad")[0];
    assert!(s.is_creature(dryad) && s.object(dryad).unwrap().card.is_land());
    assert_eq!(pt(&s, dryad), (1, 1));
    assert!(s.has_keyword(bf(&s, P0, &AUTUMN_WILLOW_HARMONY), Keyword::Hexproof));
    let green = |card: &OracleId| {
        let i = s
            .abilities_of(bf(&s, P0, card))
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        let s = activate(&s, P0, bf(&s, P0, card), i, vec![], Payment::default()).unwrap();
        assert!(s.stack.is_empty(), "a mana ability");
        s.player(P0).mana_pool.get(ManaType::Green)
    };
    assert_eq!(green(&DRYAD_ARBOR), 2);
    assert_eq!(green(&FOREST), 1);
    assert_eq!(green(&LLANOWAR_ELVES), 1);
}

#[test]
fn greensleeves_makes_a_badger_mills_for_permanents_and_grows_your_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENSLEEVES, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GREENSLEEVES, CounterKind::Loyalty, 3)
        .library(P0, &[LIGHTNING_BOLT, FOREST, SERRA_ANGEL, ISLAND])
        .build();
    let run = |f: &str| resolve_top(&use_ability(&s, P0, &GREENSLEEVES, f, vec![]).unwrap());
    let badger = run("Giant Badger");
    let id = bf(&badger, P0, &GIANT_BADGER);
    assert_eq!(pt(&badger, id), (2, 2));
    assert!(badger.object(id).unwrap().card.is_token);

    let milled = run("Mill three");
    assert!(milled.pending.is_none());
    assert!(milled.find_in_hand(P0, &FOREST).is_some());
    assert!(milled.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(milled.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(milled.player(P0).library.len(), 1);

    let big = run("8/8");
    let bears = bf(&big, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&big, bears), (8, 8));
    assert!(big.has_keyword(bears, Keyword::Trample));
    assert_eq!(pt(&big, bf(&big, P1, &HILL_GIANT)), (3, 3));
}

#[test]
fn maular_doubles_big_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[MAULAR_THE_NEXT_EVOLUTION, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let maular = bf(&s, P0, &MAULAR_THE_NEXT_EVOLUTION);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[maular, bears], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, maular), (20, 20));
    assert_eq!(pt(&s, bears), (2, 2));
}

#[test]
fn meatsqueak_hoards_food_by_sevens() {
    let food = || CardDefinition::artifact_token("Food", &["Food"]);
    let pile = |n: usize| {
        let s = (0..n).fold(
            Scenario::new().battlefield(P0, &[MEATSQUEAK_HOARD_LORD]),
            |s, _| s.permanent(P0, food()),
        );
        let s = s.permanent(P1, food()).build();
        pt(&s, bf(&s, P0, &MEATSQUEAK_HOARD_LORD))
    };
    assert_eq!(pile(6), (2, 3), "the opponent's don't count");
    assert_eq!(pile(7), (5, 6));
    assert_eq!(pile(13), (5, 6));
    assert_eq!(pile(14), (8, 9));

    let s = Scenario::new()
        .battlefield(P0, &[MEATSQUEAK_HOARD_LORD])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let kill = |s: &GameState, c: &OracleId| {
        let t = vec![Target::Object(bf(s, P1, c))];
        resolve_stack(&cast(s, P0, &MURDER, t, Payment::from_pool()))
    };
    let s = kill(&kill(&s, &GRIZZLY_BEARS), &HILL_GIANT);
    assert_eq!(tokens(&s, P0, "Food").len(), 1, "once each turn");
}

/// Rules 107.3 / 603.2h: X becomes 5 for one permanent spell or one ability
/// a turn.
#[test]
fn glava_makes_x_five_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GLAVA_FIVE_ADVENTS_MAGE, HELIX_PINNACLE])
        .hand(P0, &[WALKING_BALLISTA])
        .mana(P0, ManaType::Green, 4)
        .build();
    let pinnacle = bf(&s, P0, &HELIX_PINNACLE);
    let towers = |s: &GameState| {
        s.object(pinnacle)
            .unwrap()
            .counter(&CounterKind::Named("tower".into()))
    };
    let build = |s: &GameState| {
        activate_x(
            s,
            P0,
            pinnacle,
            ability_index(s, pinnacle, "{X}"),
            vec![],
            Payment::from_pool(),
            1,
        )
        .unwrap()
    };
    let ballista =
        |s: &GameState| cast_x(s, P0, &WALKING_BALLISTA, vec![], 1, Payment::from_pool());
    let declined = resolve_stack(&option(&resolve_top(&build(&s)), P0, 0));
    assert_eq!(towers(&declined), 1);
    let again = resolve_stack(&option(&resolve_top(&build(&declined)), P0, 1));
    assert_eq!(towers(&again), 6, "declining doesn't use it up");
    let after = ballista(&again);
    assert_eq!(after.stack.len(), 1, "once this turn");
    assert_eq!(
        pt(
            &resolve_top(&after),
            bf(&resolve_top(&after), P0, &WALKING_BALLISTA)
        ),
        (1, 1)
    );

    let s = resolve_stack(&option(&resolve_top(&ballista(&s)), P0, 1));
    assert_eq!(pt(&s, bf(&s, P0, &WALKING_BALLISTA)), (5, 5));
}
