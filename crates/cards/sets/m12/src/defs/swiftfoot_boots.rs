use crate::ids::SWIFTFOOT_BOOTS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Swiftfoot Boots: Equipped creature has hexproof and haste. Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SWIFTFOOT_BOOTS, "Swiftfoot Boots", "{2}", "{1}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Hexproof))
        .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
}
