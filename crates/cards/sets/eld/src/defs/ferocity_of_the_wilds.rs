use crate::ids::FEROCITY_OF_THE_WILDS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ferocity of the Wilds: Attacking non-Human creatures you control get +1/+0 and have trample.
pub fn card() -> CardDefinition {
    let filter = || {
        ObjectFilter::creature()
            .attacking()
            .not_subtype("Human")
            .you_control()
    };
    CardDefinition::enchantment(FEROCITY_OF_THE_WILDS, "Ferocity of the Wilds", "{2}{R}")
        .with_ability(Ability::anthem(filter(), 1, 0))
        .with_ability(Ability::grant(filter(), Trample))
}
