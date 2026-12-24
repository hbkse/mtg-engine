use crate::ids::FENCERS_MAGEMARK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fencer's Magemark: Enchant creature
// Creatures you control that are enchanted get +1/+1 and have first strike.
pub fn card() -> CardDefinition {
    let enchanted = || ObjectFilter::creature().you_control().enchanted(true);
    CardDefinition::aura(
        FENCERS_MAGEMARK,
        "Fencer's Magemark",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(enchanted(), 1, 1))
    .with_ability(Ability::grant(enchanted(), Keyword::FirstStrike))
}
