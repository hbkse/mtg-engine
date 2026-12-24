use crate::helpers::*;
use crate::ids::YOTIAN_DISSIDENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yotian Dissident: Whenever an artifact you control enters, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOTIAN_DISSIDENT,
        "Yotian Dissident",
        "{G}{W}",
        &["Human", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![TargetSpec::object(creatures_you_control())],
            plus_counter(0),
        )
        .with_text("Whenever an artifact you control enters, put a +1/+1 counter on target creature you control."),
    )
}
