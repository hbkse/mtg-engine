//! Behaviour tests for the red The Dark (DRK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Mana Clash: "You and target opponent each flip a coin. Mana Clash deals 1
/// damage to each player whose coin comes up tails. Repeat this process
/// until both players' coins come up heads on the same flip." Each point is
/// dealt separately; prevented damage doesn't end it.
#[test]
fn mana_clash_repeats_until_both_are_heads() {
    let clash = |seed: u64| {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[MANA_CLASH])
            .mana(P0, ManaType::Red, 1)
            .build();
        assert!(
            try_cast(
                &s,
                P0,
                &MANA_CLASH,
                vec![Target::Player(P0)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = cast(
            &s,
            P0,
            &MANA_CLASH,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let since = s.history.this_turn.len();
        let s = resolve_top(&s);
        let flips = |p: PlayerId| {
            s.history.this_turn[since..]
                .iter()
                .filter(|e| {
                    matches!(e, GameEvent::CoinsFlipped { player, won: None, .. } if *player == p)
                })
                .count() as i32
        };
        let hits = |p: PlayerId| {
            s.history.this_turn[since..]
                .iter()
                .filter(|e| {
                    matches!(e, GameEvent::RecipientDealtDamage { player: Some(q), .. } if *q == p)
                })
                .count() as i32
        };
        assert_eq!(flips(P0), flips(P1));
        let lost = [20 - s.player(P0).life, 20 - s.player(P1).life];
        assert_eq!(lost, [hits(P0), hits(P1)], "1 damage at a time");
        // Every flip but the last had a tails.
        let repeats = flips(P0) - 1;
        assert!(lost[0].max(lost[1]) <= repeats && repeats <= lost[0] + lost[1]);
        (flips(P0), lost)
    };
    let all: Vec<_> = (0..30).map(clash).collect();
    assert!(all.iter().any(|(n, _)| *n == 1));
    assert!(all.iter().any(|(n, lost)| *n > 3 && lost[0] != lost[1]));
}
