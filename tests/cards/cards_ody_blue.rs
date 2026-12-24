//! Behaviour tests for the blue Odyssey (ODY) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Aether Burst: one target, and one more for each Aether Burst in a
/// graveyard.
#[test]
fn aether_burst_takes_more_for_each_in_graveyards() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, WIND_DRAKE])
        .hand(P0, &[AETHER_BURST])
        .graveyard(P1, &[AETHER_BURST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let all: Vec<_> = s
        .objects_matching(&ObjectFilter::creature(), P0, None)
        .into_iter()
        .map(obj)
        .collect();
    let pay = Payment::from_pool();
    assert!(try_cast(&s, P0, &AETHER_BURST, all.clone(), pay.clone()).is_err());
    let s = resolve_top(&cast(&s, P0, &AETHER_BURST, all[..2].to_vec(), pay));
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Bamboozle: four revealed, two milled, the rest put back in the order
/// chosen.
#[test]
fn bamboozle_mills_two_and_orders_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[BAMBOOZLE])
        .library(P1, &[FOREST, SHOCK, OPT, PONDER, MURDER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let at = |c: &OracleId| find_in_library(&s, P1, c).unwrap();
    let (forest, shock, opt, ponder) = (at(&FOREST), at(&SHOCK), at(&OPT), at(&PONDER));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BAMBOOZLE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![forest, opt]);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P0,
                choice: EffectChoice::OrderCards { bottom: false, .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = choose(&s, P0, vec![ponder, shock]);
    assert_eq!(s.player(P1).library.len(), 3);
    let top: Vec<_> = s
        .player(P1)
        .library
        .iter()
        .map(|c| s.object(*c).unwrap().card.name.clone())
        .collect();
    assert_eq!(top, ["Ponder", "Shock", "Murder"]);
}

/// Cultural Exchange: as many of one player's as of the other's change
/// hands for good.
#[test]
fn cultural_exchange_swaps_equal_numbers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, WIND_DRAKE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CULTURAL_EXCHANGE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CULTURAL_EXCHANGE,
        vec![Target::Player(P0), Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bears]);
    assert!(s.pending.is_none());
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.object(giant).unwrap().controller, P0);
}

/// Laquatus's Creativity: the discard is the number drawn for, the hand's
/// size as it resolves.
#[test]
fn laquatuss_creativity_draws_and_discards_the_hand_size() {
    let s = Scenario::new()
        .hand(P0, &[LAQUATUSS_CREATIVITY])
        .hand(P1, &[SHOCK, OPT])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let (shock, opt) = (
        s.find_in_hand(P1, &SHOCK).unwrap(),
        s.find_in_hand(P1, &OPT).unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAQUATUSS_CREATIVITY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 4);
    let s = choose(&s, P1, vec![shock, opt]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Phantom Whelp goes home at end of combat.
#[test]
fn phantom_whelp_returns_at_end_of_combat() {
    let s = Scenario::new().battlefield(P0, &[PHANTOM_WHELP]).build();
    let whelp = s.find_on_battlefield(P0, &PHANTOM_WHELP).unwrap();
    let s = hit_unblocked(&s, whelp);
    assert_eq!(s.player(P1).life, 18);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_in_hand(P0, &PHANTOM_WHELP).is_some());
}

/// Predict: two cards for the named card, one otherwise.
#[test]
fn predict_draws_two_for_the_named_card() {
    let s = Scenario::new()
        .hand(P0, &[PREDICT])
        .library(P1, &[SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREDICT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(name(&s, P0, "Shock").player(P0).hand.len(), 2);
    assert_eq!(name(&s, P0, "Opt").player(P0).hand.len(), 1);
}

/// Rites of Refusal: {3} for each card discarded; nothing discarded, nothing
/// to pay.
#[test]
fn rites_of_refusal_asks_three_for_each_discarded_card() {
    let s = Scenario::new()
        .hand(P0, &[RITES_OF_REFUSAL, SHOCK, OPT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let (shock, opt) = (
        s.find_in_hand(P0, &SHOCK).unwrap(),
        s.find_in_hand(P0, &OPT).unwrap(),
    );
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITES_OF_REFUSAL,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let countered = choose(&s, P0, vec![shock, opt]);
    let countered = if countered.pending.is_some() {
        pay(&countered, P0, None)
    } else {
        countered
    };
    assert!(countered.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

fn doppelganger() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SHIFTY_DOPPELGANGER])
        .hand(P0, &[HILL_GIANT])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Black, 3)
        .build();
    let it = s.find_on_battlefield(P0, &SHIFTY_DOPPELGANGER).unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&activate(&s, P0, it, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![giant]);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Haste));
    s
}

/// Shifty Doppelganger: the creature is sacrificed at the end step and the
/// Doppelganger comes back from exile.
#[test]
fn shifty_doppelganger_comes_back_for_the_sacrifice() {
    let s = through_end_step(&doppelganger());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SHIFTY_DOPPELGANGER).is_some());
}

/// Its ruling: the creature gone before the end step, the Doppelganger stays
/// in exile.
#[test]
fn shifty_doppelganger_stays_exiled_without_the_sacrifice() {
    let s = doppelganger();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &SHIFTY_DOPPELGANGER).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Standstill: the caster's opponent draws three.
#[test]
fn standstill_gives_the_casters_opponent_three_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[STANDSTILL])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &STANDSTILL).is_some());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 3));
}

/// Cephalid Shrine: free with no card of that name in a graveyard, {X}
/// otherwise.
#[test]
fn cephalid_shrine_taxes_repeated_names() {
    let s = Scenario::new()
        .battlefield(P0, &[CEPHALID_SHRINE])
        .hand(P0, &[SHOCK])
        .graveyard(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(pay(&s, P0, None).stack.is_empty());
    let s = resolve_top(&pay(&s, P0, Some(Payment::from_pool())));
    assert_eq!(s.player(P1).life, 18);
}

/// Divert: the target changes unless {2} is paid; a spell with two targets
/// can't be chosen.
#[test]
fn divert_changes_the_target_of_a_single_target_spell() {
    let s = Scenario::new()
        .hand(P0, &[DIVERT, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVERT,
        vec![obj(shock)],
        Payment::from_pool(),
    ));
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) => pay(&s, P0, None),
        _ => s,
    };
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}
