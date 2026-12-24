use crate::helpers::*;
use crate::ids::ELDERLEAF_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elderleaf Mentor: When this creature enters, create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDERLEAF_MENTOR,
        "Elderleaf Mentor",
        "{3}{G}",
        &["Elf", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("khm", token_ids::ELF_WARRIOR_1_1_GREEN),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 green Elf Warrior creature token."),
    )
}
