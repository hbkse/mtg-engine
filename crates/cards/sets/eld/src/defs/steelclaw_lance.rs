use crate::helpers::*;
use crate::ids::STEELCLAW_LANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Steelclaw Lance: Equipped creature gets +2/+2.
// Equip Knight {1}
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(STEELCLAW_LANCE, "Steelclaw Lance", "{B}{R}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature().subtype("Knight"),
        })
}
