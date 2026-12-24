use crate::helpers::*;
use crate::ids::EAGER_GLYPHMAGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eager Glyphmage: When this creature enters, create a 1/1 white and black Inkling creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EAGER_GLYPHMAGE, "Eager Glyphmage", "{3}{W}", &["Cat", "Cleric"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("sos", token_ids::INKLING_1_1_WHITE_BLACK), 1))
                .with_text("When this creature enters, create a 1/1 white and black Inkling creature token with flying."),
        )
}
