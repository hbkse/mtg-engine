use crate::helpers::*;
use crate::ids::BREAKING_OF_THE_FELLOWSHIP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Breaking of the Fellowship: Target creature an opponent controls deals damage equal to its power to another target creature that player controls. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BREAKING_OF_THE_FELLOWSHIP,
        "Breaking of the Fellowship",
        "{1}{R}",
    )
    .spell(
        vec![
            TargetSpec::creature().opponent_controls(),
            TargetSpec::object(ObjectFilter::creature().controlled_by_target_or_its_controller(0))
                .different_from_target(0),
        ],
        Effect::seq(vec![
            deals_its(0, 1, Quantity::Power),
            Effect::ring_tempts_you(),
        ]),
    )
}
