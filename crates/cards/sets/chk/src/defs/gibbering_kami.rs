use crate::ids::GIBBERING_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Gibbering Kami: Flying
// Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIBBERING_KAMI,
        "Gibbering Kami",
        "{3}{B}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::soulshift(3))
}
