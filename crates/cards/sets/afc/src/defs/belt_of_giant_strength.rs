use crate::helpers::*;
use crate::ids::BELT_OF_GIANT_STRENGTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Belt of Giant Strength: Equipped creature has base power and toughness 10/10.
// Equip {10}. This ability costs {X} less to activate, where X is the power of the creature it targets.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BELT_OF_GIANT_STRENGTH, "Belt of Giant Strength", "{1}{G}")
        .with_subtypes(&["Equipment"])
        .with_ability(becomes(CharacteristicChanges {
            set_base_pt: Some((10, 10)),
            ..Default::default()
        }))
        .with_ability(Ability::EquipCostsLess {
            cost: cost("{10}"),
            less: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        })
}
