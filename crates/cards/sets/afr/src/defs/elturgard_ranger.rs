use crate::helpers::*;
use crate::ids::ELTURGARD_RANGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elturgard Ranger: Reach
// When this creature enters, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELTURGARD_RANGER,
        "Elturgard Ranger",
        "{4}{G}",
        &["Human", "Elf", "Ranger"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("afr", token_ids::WOLF_2_2_GREEN),
            1,
        ))
        .with_text("When this creature enters, create a 2/2 green Wolf creature token."),
    )
}
