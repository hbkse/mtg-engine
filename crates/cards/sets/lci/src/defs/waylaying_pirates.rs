use crate::helpers::*;
use crate::ids::WAYLAYING_PIRATES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Waylaying Pirates: When this creature enters, if you control an artifact, tap target artifact or creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAYLAYING_PIRATES,
        "Waylaying Pirates",
        "{3}{U}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![TargetSpec::object(artifact_or_creature().opponent_controls())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, if you control an artifact, tap target artifact or creature an opponent controls and put a stun counter on it."),
    )
}
