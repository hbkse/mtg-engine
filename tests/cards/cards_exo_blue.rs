//! Exodus (EXO): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn licid_on(s: &GameState, licid: &OracleId, host: ObjectId) -> GameState {
    let id = s.find_on_battlefield(P0, licid).unwrap();
    resolve_top(
        &activate(
            s,
            P0,
            id,
            0,
            vec![Target::Object(host)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

fn end_it(s: &GameState) -> GameState {
    let index = queries::special_actions(s, P0)[0].index;
    act(
        s,
        GameAction::TakeSpecialAction {
            player: P0,
            index,
            payment: Payment::from_pool(),
        },
    )
}

#[test]
fn dominating_licid_takes_control_until_paid_off() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMINATING_LICID])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = licid_on(&s, &DOMINATING_LICID, bear);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let s = end_it(&s);
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

/// Keeper of the Mind: two more cards in hand than you.
#[test]
fn keeper_of_the_mind_asks_its_condition_as_it_is_activated() {
    let start = |cards: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[KEEPER_OF_THE_MIND])
            .hand(P0, &[FOREST])
            .hand(P1, cards)
            .unknown_library(P0, 1)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let keeper = s.find_on_battlefield(P0, &KEEPER_OF_THE_MIND).unwrap();
        activate(
            &s,
            P0,
            keeper,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(start(&[FOREST, FOREST]).is_err());
    let s = resolve_top(&start(&[FOREST, FOREST, FOREST]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Fade Away: for each creature its controller pays {1} or sacrifices a
/// permanent, all sacrifices together after the choices.
#[test]
fn fade_away_asks_for_mana_or_permanents() {
    let s = Scenario::new()
        .hand(P0, &[FADE_AWAY])
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(
            P1,
            &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL, FOREST, FOREST],
        )
        .mana(P1, ManaType::Green, 1)
        .build();
    let elves = s.battlefield[0];
    let theirs = s.battlefield[1..].to_vec();
    let s = resolve_top(&cast(&s, P0, &FADE_AWAY, vec![], Payment::from_pool()));
    // You: one creature, nothing paid: the Elves are your only permanent.
    let s = option(&s, P0, 0);
    let s = match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) => pay(&s, P0, Some(Payment::default())),
        _ => s,
    };
    assert!(s.object(elves).is_some(), "not yet");
    // The opponent: three creatures, {1} paid once, so two permanents.
    let s = option(&s, P1, 1);
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let s = choose(&s, P1, theirs[3..].to_vec());
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield, theirs[..3].to_vec());
}

/// Cunning goes away in the cleanup step after the creature attacks or
/// blocks.
#[test]
fn cunning_lasts_one_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &CUNNING, P0, &HILL_GIANT)
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.power(giant), Some(6));
    let s = resolve_stack(&attack(&s, P0, &[giant], P1));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!((s.power(giant), s.player(P1).life), (Some(6), 14));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(giant), Some(3));
}

/// Forbid: two cards discarded buy it back.
#[test]
fn forbid_is_bought_back_with_two_cards() {
    let s = plenty(Scenario::new().active_player(P1), P0)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[FORBID, FOREST, ISLAND])
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let spell = vec![Target::Object(s.stack[0].source_object())];
    let discard = |n: usize| {
        let cards = [FOREST, ISLAND].map(|c| s.find_in_hand(P0, &c).unwrap());
        let mut payment = Payment::from_pool();
        payment.additional = vec![AdditionalCost::Buyback];
        payment
            .additional
            .extend(cards[..n].iter().map(|id| AdditionalCost::Discard(*id)));
        try_cast(&s, P0, &FORBID, spell.clone(), payment)
    };
    assert!(discard(1).is_err());
    let s = resolve_top(&discard(2).unwrap());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
}
