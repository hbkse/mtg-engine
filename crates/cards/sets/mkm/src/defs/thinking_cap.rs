use crate::helpers::*;
use crate::ids::THINKING_CAP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Thinking Cap: Equipped creature gets +1/+2.
// Equip Detective {1}
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THINKING_CAP, "Thinking Cap", "{1}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature().subtype("Detective"),
        })
}
