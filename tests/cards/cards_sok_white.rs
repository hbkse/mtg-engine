//! Behaviour tests for the white Saviors of Kamigawa (SOK) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Enduring Ideal: an enchantment now and at each upkeep, though its
/// controller can't cast spells.
#[test]
fn enduring_ideal_finds_an_enchantment_every_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[ENDURING_IDEAL, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 8)
        .library(P0, &[GLORIOUS_ANTHEM, FOREST, HONOR_OF_THE_PURE, FOREST])
        .unknown_library(P1, 5)
        .build();
    let find = |s: &GameState, card: &OracleId| {
        let lib = &s.player(P0).library;
        let id = lib
            .iter()
            .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card));
        choose(s, P0, vec![*id.unwrap()])
    };
    let s = resolve_top(&cast(&s, P0, &ENDURING_IDEAL, vec![], Payment::from_pool()));
    let s = find(&s, &GLORIOUS_ANTHEM);
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
    assert!(try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err());
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = find(&resolve_top(&resolve_top(&s)), &HONOR_OF_THE_PURE);
    assert!(s.find_on_battlefield(P0, &HONOR_OF_THE_PURE).is_some());
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn try_attack(s: &GameState, attacker: ObjectId) -> Result<GameState, InvalidAction> {
    let attack = AttackDeclaration {
        attacker,
        target: AttackTarget::Player(P1),
    };
    let declare = GameAction::declare_attackers(P0, vec![attack]).build();
    apply(s, declare, &ApplyFlags::NONE)
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Michiko Konda: the player whose source dealt the damage sacrifices.
#[test]
fn michiko_konda_makes_the_attacker_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[MICHIKO_KONDA_TRUTH_SEEKER])
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&hit_unblocked(&s, bears));
    let s = choose(&s, P0, vec![on(&s, P0, &FOREST)]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(
        s.find_on_battlefield(P1, &MICHIKO_KONDA_TRUTH_SEEKER)
            .is_some()
    );
}

/// Cowed by Wisdom: {1} for each card in the Aura's controller's hand, to
/// attack or to block.
#[test]
fn cowed_by_wisdom_taxes_attacks_and_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P1, &COWED_BY_WISDOM, P0, &GRIZZLY_BEARS)
        .hand(P1, &[FOREST, FOREST])
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert!(try_attack(&s, bears).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P1, &COWED_BY_WISDOM, P0, &GRIZZLY_BEARS)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert!(try_attack(&s, bears).is_ok(), "no cards, no cost");
}

/// Pure Intentions: cards an opponent makes you discard this turn come back,
/// and it comes back itself at the next end step.
#[test]
fn pure_intentions_returns_discards() {
    let s = Scenario::new()
        .hand(P0, &[MIND_ROT])
        .hand(P1, &[PURE_INTENTIONS, FOREST, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::White, 1)
        .build();
    let rot = go(&s, P0, &MIND_ROT, vec![Target::Player(P1)]);
    let t = act(&rot, GameAction::pass(P0));
    let t = resolve_top(&go(&t, P1, &PURE_INTENTIONS, vec![]));
    let t = resolve_stack(&t);
    assert_eq!(t.player(P1).hand.len(), 2, "both back");
    let s = resolve_top(&rot);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0], hand[1]]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P1, &PURE_INTENTIONS).is_some());
}
