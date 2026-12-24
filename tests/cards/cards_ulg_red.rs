//! Urza's Legacy (ULG): red cards.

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

/// `player`'s Goblin Welder swaps the two.
fn weld(s: &GameState, field: ObjectId, card: ObjectId) -> Result<GameState, InvalidAction> {
    activate(
        s,
        P0,
        on(s, P0, &GOBLIN_WELDER),
        0,
        vec![Target::Object(field), Target::Object(card)],
        Payment::default(),
    )
}

/// Both change places at once, for either player, within one player's.
#[test]
fn goblin_welder_swaps_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_WELDER])
        .battlefield(P1, &[SOL_RING])
        .graveyard(P1, &[MEMNITE])
        .graveyard(P0, &[MEMNITE])
        .build();
    let ring = on(&s, P1, &SOL_RING);
    let theirs = s.find_in_graveyard(P1, &MEMNITE).unwrap();
    let mine = s.find_in_graveyard(P0, &MEMNITE).unwrap();
    assert!(weld(&s, ring, mine).is_err());
    let s = resolve_top(&weld(&s, ring, theirs).unwrap());
    on(&s, P1, &MEMNITE);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// With either target gone, nothing moves.
#[test]
fn goblin_welder_needs_both_targets() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GOBLIN_WELDER])
        .battlefield(P1, &[SOL_RING])
        .graveyard(P1, &[MEMNITE])
        .hand(P0, &[SHATTER])
        .build();
    let ring = on(&s, P1, &SOL_RING);
    let card = s.find_in_graveyard(P1, &MEMNITE).unwrap();
    let s = weld(&s, ring, card).unwrap();
    let s = play_out(&s, P0, &SHATTER, vec![Target::Object(ring)]);
    assert!(s.find_in_graveyard(P1, &MEMNITE).is_some());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// The damage is the number sacrificed, chosen as it resolves.
#[test]
fn last_ditch_effort_counts_the_sacrificed() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LAST_DITCH_EFFORT])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .build();
    let s = play_out(&s, P0, &LAST_DITCH_EFFORT, vec![Target::Player(P1)]);
    let both = vec![on(&s, P0, &BEAR_CUB), on(&s, P0, &HILL_GIANT)];
    assert_eq!(choose(&s, P0, both).player(P1).life, 18);
    assert_eq!(choose(&s, P0, vec![]).player(P1).life, 20);
}

/// The target comes first, then the card is discarded at random; the damage
/// is its mana value.
#[test]
fn pyromancy_deals_the_discarded_cards_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PYROMANCY])
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let it = on(&s, P0, &PYROMANCY);
    let s = activate(
        &s,
        P0,
        it,
        0,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(resolve_top(&s).player(P1).life, 15);
}

/// All the counters come off as a cost, and count.
#[test]
fn molten_hydra_shoots_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLTEN_HYDRA])
        .counters(P0, &MOLTEN_HYDRA, CounterKind::PlusOnePlusOne, 3)
        .build();
    let hydra = on(&s, P0, &MOLTEN_HYDRA);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hydra,
            1,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.player(P1).life, s.power(hydra)), (17, Some(1)));
}

/// The rest attack only when it does.
#[test]
fn viashino_bey_brings_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_BEY, BEAR_CUB])
        .build();
    let s = to_declare_attackers(&s);
    let bey = on(&s, P0, &VIASHINO_BEY);
    let bear = on(&s, P0, &BEAR_CUB);
    assert!(try_declare_attack(&s, P0, &[bey], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[bey, bear], P1).is_ok());
    assert!(try_declare_attack(&s, P0, &[bear], P1).is_ok());
}
