use crate::helpers::*;
use crate::ids::SIGIL_OF_DISTINCTION;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Sigil of Distinction: This Equipment enters with X charge counters on it.
// Equipped creature gets +1/+1 for each charge counter on this Equipment.
// Equip—Remove a charge counter from this Equipment.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SIGIL_OF_DISTINCTION, "Sigil of Distinction", "{X}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: charge_counters(),
            toughness: charge_counters(),
        }))
        .with_ability(Ability::equip_with(
            vec![Cost::RemoveCounters {
                counter: named("charge"),
                count: 1,
            }],
            "Remove a charge counter from this Equipment",
            false,
        ))
}
