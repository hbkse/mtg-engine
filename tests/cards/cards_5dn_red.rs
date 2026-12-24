//! Behaviour tests for the red Fifth Dawn (5DN) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Reversal of Fortune: a copy of a card in the opponent's hand is yours to
/// cast; the card stays there.
#[test]
fn reversal_of_fortune_borrows_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[REVERSAL_OF_FORTUNE])
        .hand(P1, &[LAVA_AXE, FOREST])
        .mana(P0, ManaType::Red, 6)
        .build();
    let axe = s.find_in_hand(P1, &LAVA_AXE).unwrap();
    let s = resolve_top(&go(&s, P0, &REVERSAL_OF_FORTUNE, vec![Target::Player(P1)]));
    let s = option(&choose(&s, P0, vec![axe]), P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("a copy to cast: {:?}", s.pending)
    };
    let s = cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Goblin Brawler can't be equipped: the ability can't target it.
#[test]
fn goblin_brawler_cant_be_equipped() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BRAWLER, HILL_GIANT, SKULLCLAMP])
        .hand(P0, &[MAGNETIC_THEFT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let clamp = Target::Object(on(&s, P0, &SKULLCLAMP));
    let brawler = on(&s, P0, &GOBLIN_BRAWLER);
    let s = resolve_top(&go(
        &s,
        P0,
        &MAGNETIC_THEFT,
        vec![clamp, Target::Object(brawler)],
    ));
    assert_eq!(s.power(brawler), Some(2));
}

/// Mana Geyser counts the opponents' tapped lands.
#[test]
fn mana_geyser_counts_their_tapped_lands() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[MANA_GEYSER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&go(&s, P0, &MANA_GEYSER, vec![]));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}
