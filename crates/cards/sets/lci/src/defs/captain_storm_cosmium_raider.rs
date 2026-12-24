use crate::helpers::*;
use crate::ids::CAPTAIN_STORM_COSMIUM_RAIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Captain Storm, Cosmium Raider: Whenever an artifact you control enters, put a +1/+1 counter on target Pirate you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_STORM_COSMIUM_RAIDER,
        "Captain Storm, Cosmium Raider",
        "{U}{R}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Pirate").you_control(),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever an artifact you control enters, put a +1/+1 counter on target Pirate you control."),
    )
}
