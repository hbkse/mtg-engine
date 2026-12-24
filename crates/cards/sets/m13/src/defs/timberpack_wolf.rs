use crate::helpers::*;
use crate::ids::TIMBERPACK_WOLF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Timberpack Wolf: This creature gets +1/+1 for each other creature you control named Timberpack Wolf.
pub fn card() -> CardDefinition {
    let others = || {
        count(
            ObjectFilter::creature()
                .named("Timberpack Wolf")
                .other()
                .you_control(),
        )
    };
    CardDefinition::creature(
        TIMBERPACK_WOLF,
        "Timberpack Wolf",
        "{1}{G}",
        &["Wolf"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: others(),
        toughness: others(),
    }))
}
