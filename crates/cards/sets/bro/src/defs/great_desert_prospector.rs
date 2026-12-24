use crate::helpers::*;
use crate::ids::GREAT_DESERT_PROSPECTOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Great Desert Prospector: When this creature enters, create a tapped Powerstone token for each other creature you control. (They're artifacts with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_DESERT_PROSPECTOR,
        "Great Desert Prospector",
        "{4}{W}",
        &["Human", "Artificer"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("bro", token_ids::POWERSTONE),
                count(creatures_you_control().other()),
            )
            .tapped(),
        )
        .with_text("When this creature enters, create a tapped Powerstone token for each other creature you control."),
    )
}
