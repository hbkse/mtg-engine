use crate::helpers::*;
use crate::ids::HEROIC_DEFIANCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Heroic Defiance: Enchant creature
// Enchanted creature gets +3/+3 unless it shares a color with the most common color among all permanents or a color tied for most common.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HEROIC_DEFIANCE,
        "Heroic Defiance",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(shares_most_common_color(Objects::Attached))),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
}
