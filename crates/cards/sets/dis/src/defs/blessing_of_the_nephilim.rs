use crate::ids::BLESSING_OF_THE_NEPHILIM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Blessing of the Nephilim: Enchant creature
// Enchanted creature gets +1/+1 for each of its colors.
pub fn card() -> CardDefinition {
    let colors = || Amount::Quantity {
        of: Objects::Attached,
        what: Quantity::ColorCount,
    };
    CardDefinition::aura(
        BLESSING_OF_THE_NEPHILIM,
        "Blessing of the Nephilim",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: colors(),
        toughness: colors(),
    }))
}
