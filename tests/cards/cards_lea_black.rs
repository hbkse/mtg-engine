//! Limited Edition Alpha (LEA): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn reanimate(s: &GameState, aura: &OracleId, card: ObjectId) -> GameState {
    let s = resolve_top(&cast(
        s,
        P0,
        aura,
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, aura).unwrap();
    assert_eq!(
        s.object(id).unwrap().attached_to,
        Some(card),
        "it enchants the card"
    );
    resolve_stack(&s)
}

#[test]
fn animate_dead_returns_a_creature_and_takes_it_along() {
    let s = Scenario::new()
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[ANIMATE_DEAD, DISENCHANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.player(P1).graveyard[0];
    let s = reanimate(&s, &ANIMATE_DEAD, card);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let aura = s.find_on_battlefield(P0, &ANIMATE_DEAD).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(1), Some(2)));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert!(s.object(bear).is_none());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// It targets a card with protection from black in the graveyard, but
/// can't stay attached to the creature, which is then sacrificed.
#[test]
fn animate_dead_cant_enchant_a_creature_with_protection_from_black() {
    let s = Scenario::new()
        .graveyard(P0, &[WHITE_KNIGHT])
        .hand(P0, &[ANIMATE_DEAD])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.player(P0).graveyard[0];
    let s = reanimate(&s, &ANIMATE_DEAD, card);
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// If the Aura left first, nothing happens; if the card did, the Aura goes.
#[test]
fn animate_dead_does_nothing_once_it_left() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[ANIMATE_DEAD, DISENCHANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.player(P0).graveyard[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANIMATE_DEAD,
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    let aura = s.find_on_battlefield(P0, &ANIMATE_DEAD).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// With its enters ability triggering twice, the second one finds a
/// creature on the battlefield, not a creature card: nothing returns again,
/// and the Aura stays on it.
#[test]
fn animate_dead_triggering_twice_returns_the_creature_once() {
    let s = Scenario::new()
        .battlefield(P0, &[ELESH_NORN_MOTHER_OF_MACHINES])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[ANIMATE_DEAD])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.player(P0).graveyard[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANIMATE_DEAD,
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2);
    assert_eq!(s.power(card), Some(2), "a card isn't an enchanted creature");
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_stack(&s);
    let aura = s.find_on_battlefield(P0, &ANIMATE_DEAD).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(1));
}

/// P0 casts Word of Command on P1, on `turn`'s player's turn, choosing `card`.
fn word_of_command(
    turn: PlayerId,
    hand: &[OracleId],
    lands: &[OracleId],
    card: &OracleId,
) -> GameState {
    let s = Scenario::new()
        .active_player(turn)
        .hand(P0, &[WORD_OF_COMMAND])
        .mana(P0, ManaType::Black, 2)
        .hand(P1, hand)
        .battlefield(P1, lands)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let s = if turn == P1 {
        act(&s, GameAction::pass(P1))
    } else {
        s
    };
    let on = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &WORD_OF_COMMAND, on, Payment::from_pool()));
    let card = s.find_in_hand(P1, card).unwrap();
    assert_eq!(
        s.pending.as_ref().unwrap().player(),
        P0,
        "you choose the card"
    );
    choose(&s, P0, vec![card])
}

/// They must cast it, with your choices (its target, the land tapped), and
/// Word of Command itself resolves fully before it does.
#[test]
fn word_of_command_has_them_cast_a_spell() {
    let s = word_of_command(
        P0,
        &[LIGHTNING_BOLT, FOREST],
        &[MOUNTAIN, MOUNTAIN],
        &LIGHTNING_BOLT,
    );
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    assert_eq!(s.decides_for(P1), P0);
    let refused = apply(
        &s,
        GameAction::ChooseOption {
            player: P1,
            option: 0,
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "it must be cast if it can be");
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(mountain, 0, None)],
        ..Payment::default()
    };
    let s = cast_from(&s, P1, bolt, vec![Target::Player(P1)], payment).unwrap();
    assert!(s.find_in_graveyard(P0, &WORD_OF_COMMAND).is_some());
    assert_eq!(s.decides_for(P1), P1, "they can respond on their own");
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// "You may Command your opponent to play a land": on their own turn, as
/// their land play.
#[test]
fn word_of_command_has_them_play_a_land() {
    let s = word_of_command(P1, &[LIGHTNING_BOLT, FOREST], &[], &FOREST);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert_eq!(s.lands_played_this_turn(P1), 1);
    let s = word_of_command(P0, &[LIGHTNING_BOLT, FOREST], &[], &FOREST);
    assert!(s.find_in_hand(P1, &FOREST).is_some(), "not on your turn");
}

/// A card they can't pay for stays in their hand.
#[test]
fn word_of_command_leaves_a_card_they_cant_play() {
    let s = word_of_command(P0, &[LIGHTNING_BOLT], &[FOREST], &LIGHTNING_BOLT);
    let s = option(&s, P1, 0);
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}
