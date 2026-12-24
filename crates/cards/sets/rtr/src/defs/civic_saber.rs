use crate::ids::CIVIC_SABER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Civic Saber: Equipped creature gets +1/+0 for each of its colors.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CIVIC_SABER, "Civic Saber", "{1}", "{1}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Quantity {
                of: Objects::Attached,
                what: Quantity::ColorCount,
            },
            toughness: Amount::Fixed(0),
        }),
    )
}
