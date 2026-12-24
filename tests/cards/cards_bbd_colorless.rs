//! Behaviour tests for the colorless Battlebond (BBD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Sentinel Tower: 1 plus the instants and sorceries cast before that spell
/// this turn by anyone, only during your turn.
#[test]
fn sentinel_tower_counts_the_spells_cast_before() {
    let at = |turn_of| {
        plenty(
            plenty(
                Scenario::new()
                    .active_player(turn_of)
                    .battlefield(P0, &[SENTINEL_TOWER])
                    .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
                    .hand(P1, &[SHOCK]),
                P0,
            ),
            P1,
        )
        .build()
    };
    let p1 = || vec![Target::Player(P1)];
    let s = at(P0);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = cast(&s, P0, &LIGHTNING_BOLT, p1(), Payment::from_pool());
    let s = resolve_top(&choose_targets(&s, P0, p1()));
    assert_eq!((s.player(P1).life, s.stack.len()), (19, 1));
    // The opponent's spell, in answer to the Bolt still on the stack: 2.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, p1()));
    assert_eq!(s.player(P1).life, 17);

    let s = cast(&at(P1), P1, &SHOCK, p1(), Payment::from_pool());
    assert!(s.pending.is_none() && s.stack.len() == 1);
}

/// Victory Chimes: {C} for a player you choose, without the stack; it untaps
/// in the other player's untap step too.
#[test]
fn victory_chimes_gives_mana_and_untaps_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VICTORY_CHIMES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let chimes = bf(&s, P0, &VICTORY_CHIMES);
    let i = s
        .abilities_of(chimes)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    for p in [P0, P1] {
        let chosen = Payment {
            additional: vec![AdditionalCost::ManaAbilityPlayer {
                source: chimes,
                ability: i,
                player: p,
            }],
            ..Payment::default()
        };
        let s = activate(&s, P0, chimes, i, vec![], chosen).unwrap();
        assert!(s.stack.is_empty() && s.object(chimes).unwrap().tapped);
        assert_eq!(s.player(p).mana_pool.get(ManaType::Colorless), 1);
        let theirs = advance_until(&s, |s| s.turn.active_player == P1);
        assert!(!theirs.object(chimes).unwrap().tapped);
    }
}
