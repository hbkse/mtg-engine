use crate::helpers::*;
use crate::ids::CLERIC_OF_THE_FORWARD_ORDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Cleric of the Forward Order: When this creature enters, you gain 2 life for each creature you control named Cleric of the Forward Order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLERIC_OF_THE_FORWARD_ORDER,
        "Cleric of the Forward Order",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(count(creatures_you_control().named("Cleric of the Forward Order"))),
                2,
            ),
        })
        .with_text("When this creature enters, you gain 2 life for each creature you control named Cleric of the Forward Order."),
    )
}
