use crate::ids::BODY_OF_JUKAI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Body of Jukai: Trample
// Soulshift 8 (When this creature dies, you may return target Spirit card with mana value 8 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BODY_OF_JUKAI,
        "Body of Jukai",
        "{7}{G}{G}",
        &["Spirit"],
        8,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::soulshift(8))
}
