use crate::ids::PROMISED_KANNUSHI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Promised Kannushi: Soulshift 7 (When this creature dies, you may return target Spirit card with mana value 7 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROMISED_KANNUSHI,
        "Promised Kannushi",
        "{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::soulshift(7))
}
