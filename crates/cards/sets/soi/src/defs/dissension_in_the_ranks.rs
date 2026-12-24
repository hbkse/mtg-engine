use crate::ids::DISSENSION_IN_THE_RANKS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dissension in the Ranks: Target blocking creature fights another target blocking creature.
pub fn card() -> CardDefinition {
    let blocking = || ObjectFilter::creature().is_blocking();
    CardDefinition::instant(
        DISSENSION_IN_THE_RANKS,
        "Dissension in the Ranks",
        "{3}{R}{R}",
    )
    .spell(
        vec![
            TargetSpec::object(blocking()),
            TargetSpec::object(blocking()).different_from_target(0),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
