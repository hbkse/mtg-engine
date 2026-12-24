use crate::helpers::*;
use crate::ids::SPLITSKIN_DOLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Splitskin Doll: When this creature enters, draw a card. Then discard a card unless you control another creature with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPLITSKIN_DOLL, "Splitskin Doll", "{1}{W}", &["Toy"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(1),
                Effect::when(
                    Condition::Not(Box::new(you_control_one(
                        creatures_you_control().other().max_power(2),
                    ))),
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(Amount::Fixed(1)),
                    },
                ),
            ]))
            .with_text("When this creature enters, draw a card. Then discard a card unless you control another creature with power 2 or less."),
        )
}
