use crate::helpers::*;
use crate::ids::MONOIST_CIRCUIT_FEEDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Monoist Circuit-Feeder: Flying
// When this creature enters, until end of turn, target creature you control gets +X/+0 and target creature an opponent controls gets -0/-X, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONOIST_CIRCUIT_FEEDER,
        "Monoist Circuit-Feeder",
        "{4}{B}{B}",
        &["Nautilus"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().opponent_controls(),
            ],
            // X is counted once, as the ability resolves (rule 608.2h).
            Effect::seq(vec![
                Effect::SetX(artifacts_you_control()),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::X,
                    toughness: Amount::Fixed(0),
                },
                Effect::Pump {
                    what: Objects::Target(1),
                    power: Amount::Fixed(0),
                    toughness: Amount::Scaled(Box::new(Amount::X), -1),
                },
            ]),
        )
        .with_text("When this creature enters, until end of turn, target creature you control gets +X/+0 and target creature an opponent controls gets -0/-X, where X is the number of artifacts you control."),
    )
}
