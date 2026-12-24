use crate::ids::NIGHTSOIL_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Nightsoil Kami: Soulshift 5 (When this creature dies, you may return target Spirit card with mana value 5 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSOIL_KAMI,
        "Nightsoil Kami",
        "{4}{G}{G}",
        &["Spirit"],
        6,
        4,
    )
    .with_ability(Ability::soulshift(5))
}
