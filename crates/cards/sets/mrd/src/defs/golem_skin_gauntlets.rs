use crate::helpers::*;
use crate::ids::GOLEM_SKIN_GAUNTLETS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Golem-Skin Gauntlets: Equipped creature gets +1/+0 for each Equipment attached to it.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOLEM_SKIN_GAUNTLETS, "Golem-Skin Gauntlets", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{2}"))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: count(equipment().attached_to_same_object()),
            toughness: Amount::Fixed(0),
        }))
}
