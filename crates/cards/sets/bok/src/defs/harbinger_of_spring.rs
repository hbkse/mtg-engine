use crate::ids::HARBINGER_OF_SPRING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Harbinger of Spring: Protection from non-Spirit creatures
// Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARBINGER_OF_SPRING,
        "Harbinger of Spring",
        "{4}{G}",
        &["Spirit"],
        2,
        1,
    )
    .with_ability(Ability::soulshift(4))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::creature().not_subtype("Spirit"),
    ))
}
