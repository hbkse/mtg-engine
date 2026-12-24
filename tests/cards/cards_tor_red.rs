//! Behaviour tests for the red Torment (TOR) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Crazed Firecat: a counter for each flip won before the first loss.
#[test]
fn crazed_firecat_counts_the_flips_it_wins() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..20 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[CRAZED_FIRECAT])
            .mana(P0, ManaType::Red, 7)
            .build();
        let s = cast(&s, P0, &CRAZED_FIRECAT, vec![], Payment::from_pool());
        let s = resolve_stack(&s);
        let it = s.find_on_battlefield(P0, &CRAZED_FIRECAT).unwrap();
        seen.insert(s.power(it).unwrap() - 4);
    }
    assert!(seen.contains(&0) && seen.contains(&1) && seen.len() > 2);
}

/// Devastating Dreams: X cards at random, X lands each, X to each creature.
#[test]
fn devastating_dreams_scales_with_the_discard() {
    let s = Scenario::new()
        .hand(P0, &[DEVASTATING_DREAMS, SHOCK, OPT, PONDER])
        .battlefield(P0, &[FOREST, HILL_GIANT])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_x(&s, P0, &DEVASTATING_DREAMS, vec![], 2, Payment::from_pool());
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&s);
    let lands: Vec<_> = s
        .objects_matching(
            &ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            P1,
            None,
        )
        .into_iter()
        .take(2)
        .collect();
    let s = choose(&s, P1, lands);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Flaming Gambit: the player may put it on a creature of theirs.
#[test]
fn flaming_gambit_may_be_taken_by_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FLAMING_GAMBIT])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_x(
        &s,
        P0,
        &FLAMING_GAMBIT,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let taken = choose(&s, P1, vec![giant]);
    assert_eq!(taken.player(P1).life, 20);
    assert!(taken.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(choose(&s, P1, vec![]).player(P1).life, 17);
}

/// Longhorn Firebeast: 5 damage taken, the Firebeast sacrificed.
#[test]
fn longhorn_firebeast_offers_five_damage() {
    let s = Scenario::new()
        .hand(P0, &[LONGHORN_FIREBEAST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast(&s, P0, &LONGHORN_FIREBEAST, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    let taken = option(&s, P1, 1);
    assert_eq!(taken.player(P1).life, 15);
    assert!(taken.find_in_graveyard(P0, &LONGHORN_FIREBEAST).is_some());
    let s = option(&s, P1, 0);
    assert!(s.find_on_battlefield(P0, &LONGHORN_FIREBEAST).is_some());
}

/// Petradon: both lands return, each to its owner.
#[test]
fn petradon_returns_both_lands() {
    let s = Scenario::new()
        .hand(P0, &[PETRADON, MURDER])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Red, 8)
        .mana(P0, ManaType::Black, 3)
        .build();
    let targets = vec![
        obj(s.find_on_battlefield(P0, &FOREST).unwrap()),
        obj(s.find_on_battlefield(P1, &ISLAND).unwrap()),
    ];
    let red = Payment::from_pool().with_pool((0..8).collect());
    let s = resolve_top(&cast(&s, P0, &PETRADON, vec![], red));
    let s = resolve_top(&choose_targets(&s, P0, targets));
    assert_eq!(s.exile.len(), 2);
    let it = s.find_on_battlefield(P0, &PETRADON).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Pitchstone Wall: sacrificed for the discarded card.
#[test]
fn pitchstone_wall_returns_the_discarded_card() {
    let s = Scenario::new()
        .battlefield(P0, &[PITCHSTONE_WALL])
        .permanent(P0, discarder())
        .hand(P0, &[SHOCK])
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(shock)],
        ..Payment::default()
    };
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(&s, P0, discarder, 0, vec![], paid).unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &PITCHSTONE_WALL).is_some());
}

/// Temporary Insanity: power strictly less than the graveyard.
#[test]
fn temporary_insanity_wants_less_power_than_cards() {
    for (cards, legal) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .hand(P0, &[TEMPORARY_INSANITY])
            .battlefield_tapped(P1, &[HILL_GIANT])
            .graveyard(P0, &vec![FOREST; cards])
            .mana(P0, ManaType::Red, 4)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let cast = try_cast(
            &s,
            P0,
            &TEMPORARY_INSANITY,
            vec![obj(giant)],
            Payment::from_pool(),
        );
        assert_eq!(cast.is_ok(), legal);
        if let Ok(s) = cast {
            let s = resolve_top(&s);
            let o = s.object(giant).unwrap();
            assert!(o.controller == P0 && !o.tapped);
            assert!(s.has_keyword(giant, Keyword::Haste));
        }
    }
}

/// Radiate: a copy for each other permanent and player the spell could
/// target; the original resolves last.
/// A spell with several targets, all the same one, is copied for each other
/// permanent that could be every one of them.
#[test]
fn radiate_copies_a_spell_for_each_other_target() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[LIGHTNING_BOLT, SEEDS_OF_STRENGTH, RADIATE])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let radiate = |s: &GameState| {
        let spell = obj(s.stack[0].source_object());
        try_cast(s, P0, &RADIATE, vec![spell], Payment::from_pool())
    };
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let t = resolve_top(&radiate(&bolt).unwrap());
    assert_eq!(t.stack.len(), 4, "for P0 and both creatures");
    let t = resolve_stack(&t);
    assert_eq!((t.player(P0).life, t.player(P1).life), (17, 17));
    assert!(t.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    let seeds = |at: [ObjectId; 3]| {
        let at = at.map(obj).to_vec();
        cast(&s, P0, &SEEDS_OF_STRENGTH, at, Payment::from_pool())
    };
    assert!(radiate(&seeds([cub, cub, bears])).is_err());
    let t = resolve_top(&radiate(&seeds([cub, cub, cub])).unwrap());
    assert_eq!(t.stack.len(), 2);
    let t = resolve_stack(&t);
    assert_eq!((t.power(cub), t.power(bears)), (Some(5), Some(5)));
}
