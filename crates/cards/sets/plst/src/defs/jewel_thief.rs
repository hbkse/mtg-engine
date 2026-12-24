use crate::helpers::*;
use crate::ids::JEWEL_THIEF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jewel Thief: Vigilance, trample
// When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(JEWEL_THIEF, "Jewel Thief", "{2}{G}", &["Cat", "Rogue"], 3, 3)
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("snc", token_ids::TREASURE), 1))
                .with_text("When this creature enters, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
}
