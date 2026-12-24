//! Urza's Destiny (UDS): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

/// `player` casts `card` at `targets`, and everything resolves.
fn play_out(s: &GameState, player: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, player, card, targets, Payment::from_pool()))
}

/// Any Aura in any graveyard, attached to the Drake if it can enchant it.
#[test]
fn iridescent_drake_takes_an_aura() {
    let s = |aura: &OracleId| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[IRIDESCENT_DRAKE])
            .graveyard(P1, std::slice::from_ref(aura))
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &IRIDESCENT_DRAKE,
            vec![],
            Payment::from_pool(),
        ));
        let card = s.find_in_graveyard(P1, aura).unwrap();
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(card)])
        } else {
            s
        };
        resolve_stack(&s)
    };
    let good = s(&HOLY_STRENGTH);
    let drake = on(&good, P0, &IRIDESCENT_DRAKE);
    assert_eq!(
        good.object(on(&good, P0, &HOLY_STRENGTH))
            .unwrap()
            .attached_to,
        Some(drake)
    );
    let bad = s(&LINGERING_MIRAGE);
    assert!(bad.find_in_graveyard(P1, &LINGERING_MIRAGE).is_some());
}

/// A card for each target of the opponent's: two if she's enchanted.
#[test]
fn rayne_draws_when_targeted() {
    for (aura, cards) in [(false, 1), (true, 2)] {
        let s = plenty(Scenario::new(), P1)
            .active_player(P1)
            .battlefield(P0, &[RAYNE_ACADEMY_CHANCELLOR, BEAR_CUB]);
        let s = if aura {
            s.attached(P0, &HOLY_STRENGTH, P0, &RAYNE_ACADEMY_CHANCELLOR)
        } else {
            s
        };
        let s = s
            .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .build();
        let accept = |s: &GameState| {
            let mut s = resolve_top(s);
            while s.pending.is_some() {
                s = option(&s, P0, 1);
            }
            s
        };
        let bear = Target::Object(on(&s, P0, &BEAR_CUB));
        let s = accept(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![bear],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), cards);
        let s = accept(&cast(
            &resolve_stack(&s),
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), 2 * cards);
    }
}

/// The creature goes back even if the Aura left first.
#[test]
fn disappear_returns_both() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &DISAPPEAR, P1, &BEAR_CUB)
        .hand(P0, &[DISENCHANT])
        .build();
    let aura = on(&s, P0, &DISAPPEAR);
    let index = ability_index(&s, aura, "Return");
    let s = activate(&s, P0, aura, index, vec![], Payment::from_pool()).unwrap();
    let both = resolve_top(&s);
    assert!(both.find_in_hand(P0, &DISAPPEAR).is_some());
    assert!(both.find_in_hand(P1, &BEAR_CUB).is_some());
    let s = play_out(&s, P0, &DISENCHANT, vec![Target::Object(aura)]);
    assert!(s.find_in_graveyard(P0, &DISAPPEAR).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// The target player controls it from then on.
#[test]
fn donate_gives_a_permanent_away() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SOL_RING])
        .hand(P0, &[DONATE])
        .build();
    let ring = on(&s, P0, &SOL_RING);
    let s = play_out(
        &s,
        P0,
        &DONATE,
        vec![Target::Player(P1), Target::Object(ring)],
    );
    assert_eq!(on(&s, P1, &SOL_RING), ring);
}

/// As the creature dies the Aura does too, and its counters still count.
#[test]
fn private_research_draws_for_its_pages() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &PRIVATE_RESEARCH, P0, &BEAR_CUB)
        .counters(P0, &PRIVATE_RESEARCH, CounterKind::Named("page".into()), 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .build();
    let bear = on(&s, P0, &BEAR_CUB);
    let s = play_out(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bear)]);
    assert_eq!(s.player(P0).hand.len(), 2);
}
