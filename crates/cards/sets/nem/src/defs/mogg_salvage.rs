use crate::helpers::*;
use crate::ids::MOGG_SALVAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mogg Salvage: If an opponent controls an Island and you control a Mountain, you may cast this spell without paying its mana cost.
// Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOGG_SALVAGE, "Mogg Salvage", "{2}{R}")
        // Rule 118.9: an alternative cost of nothing.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::All(vec![
                one_exists(
                    ObjectFilter::permanent()
                        .subtype("Island")
                        .opponent_controls(),
                ),
                you_control_one(ObjectFilter::permanent().subtype("Mountain")),
            ])),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
