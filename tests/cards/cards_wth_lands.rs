//! Behaviour tests for the Weatherlight (WTH) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Lotus Vale and Scorched Ruins: they enter only if two untapped lands are
/// sacrificed; "if you don't sacrifice the lands, Lotus Vale never enters".
#[test]
fn lotus_vale_and_scorched_ruins_cost_two_untapped_lands() {
    for card in [LOTUS_VALE, SCORCHED_RUINS] {
        let start = |untapped: usize| {
            let s = Scenario::new()
                .hand(P0, std::slice::from_ref(&card))
                .battlefield(P0, &vec![FOREST; untapped])
                .battlefield_tapped(P0, &[ISLAND])
                .build();
            play_land(&s, P0, &card)
        };
        let s = start(1);
        assert!(s.find_in_graveyard(P0, &card).is_some());
        assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
        let s = start(3);
        let Some(Decision::EnterOnlyIf { candidates, .. }) = s.pending.clone() else {
            panic!("{:?}", s.pending)
        };
        assert_eq!(candidates.len(), 3);
        let s = choose(&s, P0, candidates[1..].to_vec());
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(s.player(P0).graveyard.len(), 2);
        let (kind, n) = if card == LOTUS_VALE {
            (ManaType::Blue, 3)
        } else {
            (ManaType::Colorless, 4)
        };
        let action = GameAction::activate(P0, land, 1)
            .mana_choice((card == LOTUS_VALE).then_some(kind))
            .build();
        let s = act(&s, action);
        assert_eq!(s.player(P0).mana_pool.get(kind), n);
    }
}
