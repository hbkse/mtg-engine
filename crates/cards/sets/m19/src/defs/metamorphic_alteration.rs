use crate::ids::METAMORPHIC_ALTERATION;
use mtg_engine_core::card::CardDefinition;

// Metamorphic Alteration: Enchant creature
// As this Aura enters, choose a creature.
// Enchanted creature is a copy of the chosen creature.
// Rule 707.2c: the copied values are the chosen creature's as the
// effect began.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        METAMORPHIC_ALTERATION,
        "Metamorphic Alteration",
        "{1}{U}",
        mtg_engine_core::target::ObjectFilter::creature(),
    )
    .with_ability(mtg_engine_core::ability::Ability::as_enters_choose_object(
        mtg_engine_core::target::ObjectFilter::creature(),
        None,
    ))
    .with_ability(mtg_engine_core::ability::Ability::Static(
        mtg_engine_core::ability::StaticAbility::AttachedIsCopyOfChosen,
    ))
}
