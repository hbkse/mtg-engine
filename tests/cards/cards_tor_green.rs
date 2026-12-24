//! Behaviour tests for the green Torment (TOR) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Far Wanderings: one basic, or up to three at threshold.
#[test]
fn far_wanderings_finds_three_at_threshold() {
    for (cards, most) in [(6, 1), (7, 3)] {
        let s = Scenario::new()
            .hand(P0, &[FAR_WANDERINGS])
            .graveyard(P0, &vec![SHOCK; cards])
            .library(P0, &[FOREST; 5])
            .mana(P0, ManaType::Green, 3)
            .build();
        let picks = s.player(P0).library[..most].to_vec();
        let s = cast(&s, P0, &FAR_WANDERINGS, vec![], Payment::from_pool());
        let s = choose(&resolve_top(&s), P0, picks);
        let lands = ObjectFilter::permanent().tapped(true);
        assert_eq!(s.objects_matching(&lands, P0, None).len(), most);
    }
}

/// Gurzigost: two cards on the bottom each upkeep, or it goes.
#[test]
fn gurzigost_eats_your_graveyard() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GURZIGOST])
        .graveyard(P0, &[SHOCK, OPT])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let gone = option(&s, P0, 1);
    assert!(gone.find_in_graveyard(P0, &GURZIGOST).is_some());
    let mut s = option(&s, P0, 0);
    while let Some(d) = s.pending.clone() {
        s = match d {
            Decision::EffectChoice {
                choice:
                    EffectChoice::OrderCards {
                        cards,
                        bottom: true,
                    },
                ..
            } => choose(&s, P0, cards),
            other => panic!("{other:?}"),
        };
    }
    assert!(s.find_on_battlefield(P0, &GURZIGOST).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Insist: only the next creature spell.
#[test]
fn insist_protects_the_next_creature_spell() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                INSIST,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                COUNTERSPELL,
                COUNTERSPELL,
            ],
        )
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let green = |n: usize| Payment::from_pool().with_pool((0..n).collect());
    let s = resolve_top(&cast(&s, P0, &INSIST, vec![], green(1)));
    let counter = |s: &GameState| {
        let s = cast(s, P0, &GRIZZLY_BEARS, vec![], green(2));
        let bears = spell_at(&s, 0);
        let blue = s.player(P0).mana_pool.total() as usize;
        let last = Payment::from_pool().with_pool(vec![blue - 2, blue - 1]);
        resolve_stack(&cast(&s, P0, &COUNTERSPELL, vec![obj(bears)], last))
    };
    let s = counter(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = counter(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Nantuko Cultivator: a counter and a card for each land discarded.
#[test]
fn nantuko_cultivator_trades_lands() {
    let s = Scenario::new()
        .hand(P0, &[NANTUKO_CULTIVATOR, FOREST, ISLAND, SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 4)
        .build();
    let lands = vec![
        s.find_in_hand(P0, &FOREST).unwrap(),
        s.find_in_hand(P0, &ISLAND).unwrap(),
    ];
    let s = cast(&s, P0, &NANTUKO_CULTIVATOR, vec![], Payment::from_pool());
    let s = choose(&resolve_stack(&s), P0, lands);
    let it = s.find_on_battlefield(P0, &NANTUKO_CULTIVATOR).unwrap();
    assert_eq!((s.power(it), s.player(P0).hand.len()), (Some(4), 3));
}

/// Nostalgic Dreams exiles itself.
#[test]
fn nostalgic_dreams_returns_x_cards_and_goes() {
    let s = Scenario::new()
        .hand(P0, &[NOSTALGIC_DREAMS, FOREST])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let s = cast_x(&s, P0, &NOSTALGIC_DREAMS, vec![obj(shock)], 1, paid);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(s.exile.len(), 1);
}

/// Parallel Evolution: each creature token's controller gets a copy.
#[test]
fn parallel_evolution_copies_every_creature_token() {
    let s = Scenario::new()
        .hand(P0, &[CHATTER_OF_THE_SQUIRREL, PARALLEL_EVOLUTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let pool = Payment::from_pool;
    let s = resolve_top(&cast(&s, P0, &CHATTER_OF_THE_SQUIRREL, vec![], pool()));
    let s = resolve_top(&cast(&s, P0, &PARALLEL_EVOLUTION, vec![], pool()));
    let tokens = ObjectFilter::creature().token(true).you_control();
    assert_eq!(s.objects_matching(&tokens, P0, None).len(), 2);
}
