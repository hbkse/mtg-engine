use crate::ids::TORII_WATCHWARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Torii Watchward: Vigilance (Attacking doesn't cause this creature to tap.)
// Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORII_WATCHWARD,
        "Torii Watchward",
        "{4}{W}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::soulshift(4))
}
