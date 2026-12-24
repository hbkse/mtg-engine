use crate::helpers::*;
use crate::ids::WILD_RICOCHET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wild Ricochet: You may choose new targets for target instant or sorcery spell. Then copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILD_RICOCHET, "Wild Ricochet", "{2}{R}{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        Effect::seq(vec![
            // Rule 115.7d: any number of its targets may change.
            Effect::ChangeAnyTargetsOfTarget {
                target: Objects::Target(0),
            },
            // Rule 707.10c: the copy's new targets are chosen as it's made.
            Effect::copy_spell(0),
        ]),
    )
}
