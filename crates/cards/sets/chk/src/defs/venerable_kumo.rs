use crate::ids::VENERABLE_KUMO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Venerable Kumo: Reach (This creature can block creatures with flying.)
// Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERABLE_KUMO,
        "Venerable Kumo",
        "{4}{G}",
        &["Spirit"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::soulshift(4))
}
