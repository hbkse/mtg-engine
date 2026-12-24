use crate::helpers::*;
use crate::ids::SCAVENGER_FOLK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scavenger Folk: {G}, {T}, Sacrifice this creature: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCAVENGER_FOLK, "Scavenger Folk", "{G}", &["Human"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{G}, {T}, Sacrifice this creature: Destroy target artifact."),
        )
}
