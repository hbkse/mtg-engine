use crate::helpers::*;
use crate::ids::GLITTERMONGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Glittermonger: {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLITTERMONGER, "Glittermonger", "{3}{G}", &["Elf", "Rogue"], 1, 4)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
            )
            .with_text("{T}: Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
}
