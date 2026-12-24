use crate::helpers::*;
use crate::ids::COMMANDERS_PLATE;
use mtg_engine_core::ability::{Ability, CommanderText, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Commander's Plate: Equipped creature gets +3/+3 and has protection from each color that's not in your commander's color identity.
// Equip commander {3}
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(COMMANDERS_PLATE, "Commander's Plate", "{1}", "{5}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        // Rule 903.4f: without a commander, it gives no protection.
        .with_ability(Ability::Static(StaticAbility::IfCommander(
            CommanderText::ProtectionFromOtherColors,
        )))
        .with_ability(Ability::EquipQuality {
            cost: cost("{3}"),
            filter: ObjectFilter::creature().commander(),
        })
}
