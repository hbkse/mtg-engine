use crate::helpers::*;
use crate::ids::TELETHOPTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Telethopter: Tap an untapped creature you control: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TELETHOPTER, "Telethopter", "{4}", &["Thopter"], 3, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(creatures_you_control(), 1)],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("Tap an untapped creature you control: This creature gains flying until end of turn."),
        )
}
