use crate::helpers::*;
use crate::ids::CLAMAVUS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Clamavus: Proclamator Hailer — Each creature you control gets +1/+1 for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLAMAVUS,
        "Clamavus",
        "{4}{G}",
        &["Human", "Tyranid", "Artificer"],
        3,
        3,
    )
    .with_ability({
        // Rule 611.3a: counted for each creature it affects.
        let counters = || Amount::Quantity {
            of: Objects::Affected,
            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
        };
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: counters(),
            toughness: counters(),
        })
    })
}
