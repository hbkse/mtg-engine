//! Urza's Legacy (ULG): green cards.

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

/// A countered spell draws; one whose targets are gone wasn't countered.
#[test]
fn multanis_presence_draws_for_a_countered_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[MULTANIS_PRESENCE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[COUNTERSPELL])
        .unknown_library(P0, 3)
        .build();
    let bear = vec![Target::Object(on(&s, P1, &BEAR_CUB))];
    let s = cast(&s, P0, &LIGHTNING_BOLT, bear.clone(), Payment::from_pool());
    let fizzled = play_out(&s, P0, &LIGHTNING_BOLT, bear);
    assert_eq!(fizzled.player(P0).hand.len(), 0);
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = play_out(&s, P1, &COUNTERSPELL, vec![Target::Object(bolt)]);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Every enchantment goes on top of its owner's library.
#[test]
fn harmonic_convergence_puts_enchantments_on_top() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .battlefield(P1, &[MULTANIS_PRESENCE, BEAR_CUB])
        .hand(P0, &[HARMONIC_CONVERGENCE])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let s = play_out(&s, P0, &HARMONIC_CONVERGENCE, vec![]);
    let top = |p| {
        let top = s.player(p).library[0];
        s.object(top).unwrap().card.oracle_id.clone()
    };
    assert_eq!(top(P0), Some(GLORIOUS_ANTHEM));
    assert_eq!(top(P1), Some(MULTANIS_PRESENCE));
}

/// Up to two creature cards, when the opponent has three creatures.
#[test]
fn defense_of_the_heart_finds_two_creatures() {
    let s = Scenario::new()
        .step(Step::Draw)
        .active_player(P1)
        .battlefield(P0, &[DEFENSE_OF_THE_HEART])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, HILL_GIANT, FOREST])
        .unknown_library(P1, 3)
        .build();
    let two = s.player(P0).library[..2].to_vec();
    let s = choose(&resolve_top(&to_upkeep_trigger(&s)), P0, two);
    on(&s, P0, &SERRA_ANGEL);
    on(&s, P0, &HILL_GIANT);
    assert!(s.find_in_graveyard(P0, &DEFENSE_OF_THE_HEART).is_some());
}

/// The Auras on the creature it fights go, not its own.
#[test]
fn treefolk_mystic_strips_the_other_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TREEFOLK_MYSTIC])
        .attached(P0, &HOLY_STRENGTH, P0, &TREEFOLK_MYSTIC)
        .battlefield(P1, &[HILL_GIANT])
        .attached(P1, &UNHOLY_STRENGTH, P1, &HILL_GIANT)
        .build();
    let mystic = on(&s, P0, &TREEFOLK_MYSTIC);
    let s = attack(&to_declare_attackers(&s), P0, &[mystic], P1);
    let s = block(
        &to_declare_blockers(&s),
        P1,
        on(&s, P1, &HILL_GIANT),
        mystic,
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &UNHOLY_STRENGTH).is_some());
    on(&s, P0, &HOLY_STRENGTH);
}

/// Echo on a creature, a token copy of it (Double Major) and Phantasmal
/// Image as another copy: each came under its controller's control, so each
/// is to be paid for.
#[test]
fn deranged_hermit_and_its_copies_each_have_echo() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DERANGED_HERMIT, DOUBLE_MAJOR, PHANTASMAL_IMAGE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(&s, P0, &DERANGED_HERMIT, vec![], Payment::from_pool());
    let spell = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_stack(&play(&s, P0, &DOUBLE_MAJOR, spell));
    let s = play(&s, P0, &PHANTASMAL_IMAGE, vec![]);
    let s = resolve_stack(&choose(&s, P0, vec![bf(&s, P0, &DERANGED_HERMIT)]));
    let s = to_next_turn(&to_next_turn(&s));
    assert_eq!((s.turn.active_player, s.stack.len()), (P0, 3));
}
