use crate::ids::HEDRON_MATRIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hedron Matrix: Equipped creature gets +X/+X, where X is its mana value.
// Equip {4}
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::Attached,
        what: Quantity::ManaValue,
    };
    CardDefinition::equipment(HEDRON_MATRIX, "Hedron Matrix", "{4}", "{4}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: x(),
            toughness: x(),
        }),
    )
}
