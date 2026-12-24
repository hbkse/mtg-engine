use crate::helpers::*;
use crate::ids::PROFESSOR_OF_ZOOMANCY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Professor of Zoomancy: When this creature enters, create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(PROFESSOR_OF_ZOOMANCY, "Professor of Zoomancy", "{3}{G}", &["Bear", "Druid"], 4, 3)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("stx", token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES),
                1,
            ))
            .with_text("When this creature enters, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\""),
        )
}
