use crate::helpers::*;
use crate::ids::ESCAPED_EXPERIMENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Escaped Experiment: Whenever this creature attacks, target creature an opponent controls gets -X/-0 until end of turn, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESCAPED_EXPERIMENT,
        "Escaped Experiment",
        "{1}{U}",
        &["Phyrexian", "Beast"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(artifacts_you_control()), -1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, target creature an opponent controls gets -X/-0 until end of turn, where X is the number of artifacts you control."),
    )
}
