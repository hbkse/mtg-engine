use crate::helpers::*;
use crate::ids::TINYBONES_JOINS_UP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tinybones Joins Up: When Tinybones Joins Up enters, any number of target players each discard a card.
// Whenever a legendary creature you control enters, any number of target players each mill a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TINYBONES_JOINS_UP, "Tinybones Joins Up", "{B}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player().any_number()],
                Effect::Discard {
                    player: PlayerRef::EachTargetPlayer,
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("When Tinybones Joins Up enters, any number of target players each discard a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().supertype(Supertype::Legendary)),
                vec![TargetSpec::player().any_number()],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::EachTargetPlayer,
                        count: Amount::Fixed(1),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::EachTargetPlayer,
                        amount: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("Whenever a legendary creature you control enters, any number of target players each mill a card and lose 1 life."),
        )
}
