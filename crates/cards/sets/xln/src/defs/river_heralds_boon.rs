use crate::helpers::*;
use crate::ids::RIVER_HERALDS_BOON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// River Heralds' Boon: Put a +1/+1 counter on target creature and a +1/+1 counter on up to one target Merfolk.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIVER_HERALDS_BOON, "River Heralds' Boon", "{1}{G}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::permanent().subtype("Merfolk"))
                .optional()
                .separate_word(),
        ],
        Effect::seq(vec![plus_counter(0), plus_counter(1)]),
    )
}
