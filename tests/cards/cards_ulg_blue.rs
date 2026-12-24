//! Urza's Legacy (ULG): blue cards.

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

/// Two of them give each other the upkeep cost, not themselves.
#[test]
fn aura_flux_taxes_other_enchantments() {
    let s = Scenario::new()
        .step(Step::Draw)
        .active_player(P1)
        .battlefield(P0, &[AURA_FLUX, GLORIOUS_ANTHEM])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = pay(&resolve_top(&to_upkeep_trigger(&s)), P0, None);
    assert!(s.stack.is_empty());
    on(&s, P0, &AURA_FLUX);
    assert!(s.find_in_graveyard(P0, &GLORIOUS_ANTHEM).is_some());
}

/// The old counters come off, and X new ones go on.
#[test]
fn anthroplasm_trades_its_counters_for_x() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ANTHROPLASM])
        .battlefield(P0, &[CONCORDANT_CROSSROADS])
        .build();
    let s = play_out(&s, P0, &ANTHROPLASM, vec![]);
    let it = on(&s, P0, &ANTHROPLASM);
    assert_eq!(s.power(it), Some(2));
    let index = ability_index(&s, it, "Remove all");
    let s = activate_x(&s, P0, it, index, vec![], Payment::from_pool(), 5).unwrap();
    assert_eq!(resolve_top(&s).power(it), Some(5));
}

/// The first five life count, and the extra turn comes though the
/// enchantment is gone.
#[test]
fn second_chance_gives_another_turn() {
    let s = Scenario::new()
        .step(Step::Draw)
        .active_player(P1)
        .battlefield(P0, &[SECOND_CHANCE])
        .life(P0, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&to_upkeep_trigger(&s));
    assert!(s.find_in_graveyard(P0, &SECOND_CHANCE).is_some());
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number > turn && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.turn.active_player, P0);
}

/// One of the three abilities, whichever its controller picks.
#[test]
fn walking_sponge_takes_one_keyword() {
    let s = Scenario::new()
        .battlefield(P0, &[WALKING_SPONGE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = on(&s, P1, &SERRA_ANGEL);
    let sponge = on(&s, P0, &WALKING_SPONGE);
    let s = activate(
        &s,
        P0,
        sponge,
        0,
        vec![Target::Object(angel)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let flying = option(&s, P0, 0);
    assert!(!flying.has_keyword(angel, Keyword::Flying));
    assert!(flying.has_keyword(angel, Keyword::Vigilance));
    assert!(option(&s, P0, 1).has_keyword(angel, Keyword::Flying));
}
