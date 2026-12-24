use crate::ids::KAMI_OF_LUNACY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Kami of Lunacy: Flying
// Soulshift 5 (When this creature dies, you may return target Spirit card with mana value 5 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_LUNACY,
        "Kami of Lunacy",
        "{4}{B}{B}",
        &["Spirit"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::soulshift(5))
}
