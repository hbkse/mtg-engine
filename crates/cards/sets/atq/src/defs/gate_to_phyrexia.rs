use crate::helpers::*;
use crate::ids::GATE_TO_PHYREXIA;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Gate to Phyrexia: Sacrifice a creature: Destroy target artifact. Activate only during your upkeep and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GATE_TO_PHYREXIA, "Gate to Phyrexia", "{B}{B}").with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(creatures_you_control())],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
        })
        .with_text("Sacrifice a creature: Destroy target artifact. Activate only during your upkeep and only once each turn."),
    )
}
