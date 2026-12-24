use crate::ids::THOUSAND_LEGGED_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Thousand-legged Kami: Soulshift 7 (When this creature dies, you may return target Spirit card with mana value 7 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUSAND_LEGGED_KAMI,
        "Thousand-legged Kami",
        "{6}{G}{G}",
        &["Spirit"],
        6,
        6,
    )
    .with_ability(Ability::soulshift(7))
}
