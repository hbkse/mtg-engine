//! Behaviour tests for the blue Limited Edition Alpha (LEA) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Drain Power: "Target player activates a mana ability of each land they
/// control. Then that player loses all unspent mana and you add the mana
/// lost this way." Rulings: that player chooses which mana ability and
/// which mana; mana they had already is lost, and added, too.
#[test]
fn drain_power_moves_the_target_players_mana() {
    let s = Scenario::new()
        .hand(P0, &[DRAIN_POWER])
        .battlefield(P1, &[STEAM_VENTS, FOREST])
        .battlefield_tapped(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::White, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &DRAIN_POWER,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let vents = s.find_on_battlefield(P1, &STEAM_VENTS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    let s = activate_for_mana(&s, P1, vents, 0, Payment::default(), ManaType::Red).unwrap();
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).mana_pool.total(), 0);
    let pool = &s.player(P0).mana_pool;
    for kind in [ManaType::White, ManaType::Red, ManaType::Green] {
        assert_eq!(pool.get(kind), 1);
    }
    assert_eq!(pool.total(), 3);
}

/// Drain Power on its caster: the mana is lost and added again (106.13).
#[test]
fn drain_power_may_target_its_caster() {
    let s = Scenario::new()
        .hand(P0, &[DRAIN_POWER])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let me = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P0, &DRAIN_POWER, me, Payment::from_pool()));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Power Leak: 2 damage at the enchanted enchantment's controller's
/// upkeep, less the mana they pay.
#[test]
fn power_leak_deals_two_less_the_mana_paid() {
    let life_after = |paid: Option<u32>| {
        let s = Scenario::new()
            .active_player(P0)
            .step(Step::End)
            .battlefield(P1, &[GLORIOUS_ANTHEM, FOREST, FOREST, FOREST])
            .unknown_library(P1, 3)
            .attached(P0, &POWER_LEAK, P1, &GLORIOUS_ANTHEM)
            .build();
        let forests = s.find_all_on_battlefield(P1, &FOREST);
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P1,
            paid.map(|n| Payment::tap(&forests[..n as usize]).times(n)),
        );
        assert!(s.pending.is_none());
        s.player(P1).life
    };
    assert_eq!(life_after(None), 18);
    assert_eq!(life_after(Some(1)), 19);
    assert_eq!(life_after(Some(2)), 20);
    assert_eq!(life_after(Some(3)), 20);
}
