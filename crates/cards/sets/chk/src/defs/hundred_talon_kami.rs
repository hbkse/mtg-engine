use crate::ids::HUNDRED_TALON_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hundred-Talon Kami: Flying
// Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNDRED_TALON_KAMI,
        "Hundred-Talon Kami",
        "{4}{W}",
        &["Spirit"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::soulshift(4))
}
