use crate::helpers::*;
use crate::ids::SPRINGJACK_SHEPHERD;
use crate::token_ids::GOAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Springjack Shepherd: Chroma — When this creature enters, create a 0/1 white Goat creature token for each white mana symbol in the mana costs of permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRINGJACK_SHEPHERD,
        "Springjack Shepherd",
        "{3}{W}",
        &["Kithkin", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("eve", GOAT),
            chroma_of_your_permanents(Color::White),
        ))
        .with_text("Chroma — When this creature enters, create a 0/1 white Goat creature token for each white mana symbol in the mana costs of permanents you control."),
    )
}
