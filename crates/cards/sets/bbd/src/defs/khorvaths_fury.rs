use crate::helpers::{count, discarded_by_that_player};
use crate::ids::KHORVATHS_FURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Khorvath's Fury: For each player, choose friend or foe. Each friend discards all cards from their hand, then draws that many cards plus one. Khorvath's Fury deals damage to each foe equal to the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KHORVATHS_FURY, "Khorvath's Fury", "{4}{R}").spell(
        vec![],
        Effect::friend_or_foe(
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachFriend,
                    count: None,
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::EachFriend,
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Plus(Box::new(discarded_by_that_player()), 1),
                    }),
                },
            ]),
            // Rule 120.4: one damage event for both players.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (
                        DamageTo::Players(PlayerRef::Controller),
                        if_foe(you_are_a_foe(), ControllerFilter::You),
                    ),
                    (
                        DamageTo::Players(PlayerRef::EachOpponent),
                        if_foe(opponent_is_a_foe(), ControllerFilter::Opponent),
                    ),
                ],
            ),
        ),
    )
}

/// "The number of cards in their hand" if that player is a foe, else 0.
fn if_foe(foe: Condition, hand: ControllerFilter) -> Amount {
    Amount::IfElse {
        condition: Box::new(foe),
        then: Box::new(count(ObjectFilter::card_in_hand().owned_by(hand))),
        otherwise: Box::new(Amount::Fixed(0)),
    }
}

fn you_are_a_foe() -> Condition {
    Condition::ForAnyPlayer {
        players: PlayerRef::EachFoe,
        condition: Box::new(Condition::SamePlayer(
            PlayerRef::ThatPlayer,
            PlayerRef::Controller,
        )),
    }
}

fn opponent_is_a_foe() -> Condition {
    Condition::ForAnyPlayer {
        players: PlayerRef::EachFoe,
        condition: Box::new(Condition::Not(Box::new(Condition::SamePlayer(
            PlayerRef::ThatPlayer,
            PlayerRef::Controller,
        )))),
    }
}
