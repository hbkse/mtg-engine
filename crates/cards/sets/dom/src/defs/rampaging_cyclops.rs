use crate::helpers::*;
use crate::ids::RAMPAGING_CYCLOPS;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Rampaging Cyclops: This creature gets -2/-0 as long as two or more creatures are blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_CYCLOPS,
        "Rampaging Cyclops",
        "{3}{R}",
        &["Cyclops"],
        4,
        4,
    )
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::creature().blocking(ObjectFilter::attached_self())),
            n: 2,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(0),
        },
    ))
}
