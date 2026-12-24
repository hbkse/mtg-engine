use crate::helpers::*;
use crate::ids::RAPACIOUS_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rapacious Dragon: Flying. When this creature enters, create two Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPACIOUS_DRAGON,
        "Rapacious Dragon",
        "{4}{R}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::when_enters(Effect::create_tokens(
        token("fdn", token_ids::TREASURE),
        2,
    )).with_text("When this creature enters, create two Treasure tokens. (They're artifacts with \"{T}, Sacrifice this token: Add one mana of any color.\")"))
}
