//! Urza's Saga (USG): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't on the battlefield"))
}

/// The two change controllers; with no target, or one gone, or neither
/// controlled by the other's player, the Drake is sacrificed.
#[test]
fn gilded_drake_exchanges_or_is_sacrificed() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[GILDED_DRAKE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[UNSUMMON])
        .build();
    let giant = on(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &GILDED_DRAKE, vec![], Payment::from_pool()));
    let drake = on(&s, P0, &GILDED_DRAKE);
    let aimed = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let swapped = resolve_top(&aimed);
    assert_eq!(swapped.object(drake).unwrap().controller, P1);
    assert_eq!(swapped.object(giant).unwrap().controller, P0);
    // It still resolves without its target.
    let s2 = act(&aimed, GameAction::pass(P0));
    let s2 = resolve_top(&cast(
        &s2,
        P1,
        &UNSUMMON,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s2 = resolve_top(&s2);
    assert!(s2.find_in_graveyard(P0, &GILDED_DRAKE).is_some());
    // "Up to one".
    let s3 = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s3.find_in_graveyard(P0, &GILDED_DRAKE).is_some());
    assert_eq!(s3.object(giant).unwrap().controller, P1);
}

/// Each player draws as many as the player who discarded the most.
#[test]
fn windfall_draws_the_greatest_number_discarded() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WINDFALL, FOREST])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &WINDFALL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).hand.len(), 3);
}

/// Both choose, then both cards enter at once.
#[test]
fn show_and_tell_puts_both_cards_in() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHOW_AND_TELL, SERRA_ANGEL])
        .hand(P1, &[HILL_GIANT, LIGHTNING_BOLT])
        .build();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &SHOW_AND_TELL, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![angel]);
    assert!(s.battlefield.is_empty());
    let s = choose(&s, P1, vec![giant]);
    on(&s, P0, &SERRA_ANGEL);
    on(&s, P1, &HILL_GIANT);
}

/// An Aura on a creature moves to another creature, not to a land.
#[test]
fn enchantment_alteration_moves_an_aura_to_the_same_type() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HOLY_STRENGTH, P0, &BEAR_CUB)
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, FOREST])
        .hand(P0, &[ENCHANTMENT_ALTERATION])
        .build();
    let aura = on(&s, P0, &HOLY_STRENGTH);
    let giant = on(&s, P1, &HILL_GIANT);
    let angel = on(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENCHANTMENT_ALTERATION,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending)
    };
    assert_eq!(
        candidates.iter().collect::<std::collections::BTreeSet<_>>(),
        [&giant, &angel].into_iter().collect()
    );
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
}

/// Its size is the mana value of the spell that woke it.
#[test]
fn veiled_sentry_is_as_big_as_the_spell() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[VEILED_SENTRY])
        .build();
    let sentry = on(&s, P1, &VEILED_SENTRY);
    let s = resolve_stack(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!((s.power(sentry), s.toughness(sentry)), (Some(5), Some(5)));
    // It's no enchantment now: another spell changes nothing.
    let s = resolve_stack(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.power(sentry), Some(5));
}

/// Its own type and tap or untap are one choice as it resolves.
#[test]
fn turnabout_taps_or_untaps_one_type() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB, FOREST, SOL_RING])
        .hand(P0, &[TURNABOUT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURNABOUT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let tapped: Vec<Vec<bool>> = (0..6)
        .filter_map(|i| {
            apply(
                &s,
                GameAction::ChooseOption {
                    player: P0,
                    option: i,
                },
                &ApplyFlags::NONE,
            )
            .ok()
        })
        .map(|s| {
            [&SOL_RING, &BEAR_CUB, &FOREST]
                .map(|c| s.object(on(&s, P1, c)).unwrap().tapped)
                .to_vec()
        })
        .collect();
    for one in 0..3 {
        let only: Vec<bool> = (0..3).map(|i| i == one).collect();
        assert!(tapped.contains(&only), "{tapped:?}");
    }
}

/// Exiled itself; hands and graveyards go back before the seven cards.
#[test]
fn time_spiral_starts_both_hands_over() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[TIME_SPIRAL, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIME_SPIRAL, vec![], Payment::from_pool()));
    exiled(&s, &TIME_SPIRAL);
    for p in [P0, P1] {
        assert_eq!(s.player(p).hand.len(), 7);
        assert!(s.player(p).graveyard.is_empty());
        assert_eq!(s.player(p).library.len(), 3);
    }
}
