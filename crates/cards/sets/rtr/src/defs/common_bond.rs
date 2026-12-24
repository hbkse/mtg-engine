use crate::helpers::*;
use crate::ids::COMMON_BOND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Common Bond: Put a +1/+1 counter on target creature.
// Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMMON_BOND, "Common Bond", "{1}{G}{W}").spell(
        // Rule 115.3: each "target" is its own word, so both may be the same.
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![
            plus_one(Objects::Target(0), 1),
            plus_one(Objects::Target(1), 1),
        ]),
    )
}
