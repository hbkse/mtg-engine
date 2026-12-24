use crate::helpers::*;
use crate::ids::ALL_THAT_GLITTERS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// All That Glitters: Enchant creature
// Enchanted creature gets +1/+1 for each artifact and/or enchantment you control.
pub fn card() -> CardDefinition {
    let permanents = || count(artifact_or_enchantment().you_control());
    CardDefinition::aura(
        ALL_THAT_GLITTERS,
        "All That Glitters",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: permanents(),
        toughness: permanents(),
    }))
}
