use crate::helpers::*;
use crate::ids::VANTRESS_GARGOYLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Vantress Gargoyle: Flying
// This creature can't attack unless defending player has seven or more cards in their graveyard.
// This creature can't block unless you have four or more cards in hand.
// {T}: Each player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VANTRESS_GARGOYLE,
        "Vantress Gargoyle",
        "{1}{U}",
        &["Gargoyle"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    // Two players: the defending player is the opponent.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                ),
                n: 7,
            }),
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You)),
            n: 4,
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{T}: Each player mills a card."),
    )
}
