//! Behaviour tests for the blue Fifth Dawn (5DN) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Spectral Shift changes a basic land type on a land, or a color word.
#[test]
fn spectral_shift_changes_words() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[SPECTRAL_SHIFT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = on(&s, P1, &FOREST);
    let target = vec![Target::Object(forest)];
    let s = cast_mode(
        &s,
        P0,
        &SPECTRAL_SHIFT,
        target,
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("words to change: {:?}", s.pending)
    };
    let word = |w: &str| effect::TextWord::BasicLandType(w.into());
    let i = options
        .iter()
        .position(|o| *o == (word("Forest"), word("Island")))
        .unwrap();
    assert!(
        options
            .iter()
            .all(|(from, _)| matches!(from, effect::TextWord::BasicLandType(_)))
    );
    let s = option(&s, P0, i);
    assert!(s.characteristics(forest).unwrap().has_subtype("Island"));
}

/// Fold into Aether: its controller may put a creature card in, only if the
/// spell was countered.
#[test]
fn fold_into_aether_offers_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, HILL_GIANT])
        .hand(P0, &[FOLD_INTO_AETHER])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = go(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&go(&s, P0, &FOLD_INTO_AETHER, vec![bolt]));
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P1, vec![giant]);
    assert!(has(&s, P1, &HILL_GIANT));
    assert_eq!(s.player(P0).life, 20);
}

/// Acquire: the opponent's artifact comes to you.
#[test]
fn acquire_takes_from_their_library() {
    let s = Scenario::new()
        .hand(P0, &[ACQUIRE])
        .library(P1, &[FOREST, DARKSTEEL_COLOSSUS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&go(&s, P0, &ACQUIRE, vec![Target::Player(P1)]));
    let it = find_in_library(&s, P1, &DARKSTEEL_COLOSSUS).unwrap();
    let s = choose(&s, P0, vec![it]);
    let it = on(&s, P0, &DARKSTEEL_COLOSSUS);
    assert_eq!(s.object(it).unwrap().owner, P1);
}
