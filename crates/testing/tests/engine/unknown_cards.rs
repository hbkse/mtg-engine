//! Unknown cards (`CardDefinition::unknown`): filler for the parts of a
//! position nobody specified, like the rest of a library. They have
//! no characteristics, so searches skip them and they can't be played; other
//! than that they move like any card.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn an_unknown_card_cannot_be_cast_or_played() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .unknown_hand(P0, 1)
        .build();
    let card = s.player(P0).hand[0];
    assert!(s.object(card).unwrap().card.unknown);
    let cast = apply(&s, GameAction::cast(P0, card).build(), &ApplyFlags::NONE);
    assert!(
        matches!(cast, Err(InvalidAction::InvalidChoice { .. })),
        "{cast:?}"
    );
    let play = apply(
        &s,
        GameAction::play_land(P0, card).build(),
        &ApplyFlags::NONE,
    );
    assert!(
        matches!(play, Err(InvalidAction::NotALand { .. })),
        "{play:?}"
    );
}

#[test]
fn searches_skip_unknown_cards_and_draws_move_them() {
    // A known Mountain on top, unknown filler under it.
    let s = Scenario::new()
        .battlefield(P0, &[ARID_MESA, FIERY_ISLET, MOUNTAIN])
        .library(P0, &[MOUNTAIN])
        .unknown_library(P0, 3)
        .build();
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert!(
        !s.object(library[0]).unwrap().card.unknown,
        "known cards are on top"
    );
    assert!(
        library[1..]
            .iter()
            .all(|id| s.object(*id).unwrap().card.unknown)
    );

    // Arid Mesa: "Search your library for a Mountain or Plains card".
    let mesa = s.find_on_battlefield(P0, &ARID_MESA).unwrap();
    let mut g = Game {
        s: apply(
            &s,
            GameAction::activate(P0, mesa, 0).build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    };
    g.resolve_top();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = g.s.pending.clone()
    else {
        panic!("expected a library search, got {:?}", g.s.pending);
    };
    assert_eq!(candidates.len(), 1, "only the known Mountain matches");
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    });

    // Fiery Islet: "{1}, {T}, Sacrifice this land: Draw a card." draws an unknown card.
    let islet = g.bf(P0, &FIERY_ISLET);
    let mountain = g.bf(P0, &MOUNTAIN);
    g.act(
        GameAction::activate(P0, islet, 1)
            .payment(Payment::tap(&[mountain]))
            .build(),
    );
    g.resolve_top();
    let hand = &g.s.player(P0).hand;
    assert_eq!(hand.len(), 1);
    assert!(g.s.object(hand[0]).unwrap().card.unknown);
}
