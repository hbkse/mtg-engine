use crate::helpers::*;
use crate::ids::CONCLAVE_CAVALIER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Conclave Cavalier: Vigilance
// When this creature dies, create two 2/2 green and white Elf Knight creature tokens with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCLAVE_CAVALIER,
        "Conclave Cavalier",
        "{G}{G}{W}{W}",
        &["Centaur", "Knight"],
        4,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("grn", token_ids::ELF_KNIGHT), 2))
            .with_text("When this creature dies, create two 2/2 green and white Elf Knight creature tokens with vigilance."),
    )
}
