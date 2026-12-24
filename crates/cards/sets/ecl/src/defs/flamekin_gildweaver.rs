use crate::helpers::*;
use crate::ids::FLAMEKIN_GILDWEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flamekin Gildweaver: Trample
// When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEKIN_GILDWEAVER,
        "Flamekin Gildweaver",
        "{3}{R}",
        &["Elemental", "Sorcerer"],
        4,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("ecl", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
}
