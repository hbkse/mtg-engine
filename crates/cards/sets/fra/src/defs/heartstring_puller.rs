use crate::helpers::*;
use crate::ids::HEARTSTRING_PULLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Heartstring Puller: Trample. When this creature enters, create a 2/2 colorless Wizard Soldier creature token named Cadet.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTSTRING_PULLER,
        "Heartstring Puller",
        "{3}{R}",
        &["Elf", "Sorcerer"],
        3,
        1,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("fra", token_ids::CADET), 1)).with_text(
            "When this creature enters, create a 2/2 colorless Wizard Soldier creature token named Cadet.",
        ),
    )
}
