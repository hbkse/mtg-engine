use crate::helpers::*;
use crate::ids::WAYFARING_GIANT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Wayfaring Giant: Domain — This creature gets +1/+1 for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAYFARING_GIANT,
        "Wayfaring Giant",
        "{5}{W}",
        &["Giant"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: domain(),
        toughness: domain(),
    }))
}
