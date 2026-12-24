use crate::helpers::*;
use crate::ids::STIMULUS_PACKAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Stimulus Package: When this enchantment enters, create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// Sacrifice a Treasure: Create a 1/1 green and white Citizen creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STIMULUS_PACKAGE, "Stimulus Package", "{2}{R}{G}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("snc", token_ids::TREASURE), 2))
                .with_text("When this enchantment enters, create two Treasure tokens."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Treasure").you_control(),
                )],
                vec![],
                Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1),
            )
            .with_text(
                "Sacrifice a Treasure: Create a 1/1 green and white Citizen creature token.",
            ),
        )
}
