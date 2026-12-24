use crate::ids::GUARDIANS_MAGEMARK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Guardian's Magemark: Flash
// Enchant creature
// Creatures you control that are enchanted get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GUARDIANS_MAGEMARK,
        "Guardian's Magemark",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(
        ObjectFilter::creature().you_control().enchanted(true),
        1,
        1,
    ))
}
