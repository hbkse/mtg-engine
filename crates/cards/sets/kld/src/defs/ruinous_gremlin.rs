use crate::helpers::*;
use crate::ids::RUINOUS_GREMLIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ruinous Gremlin: {2}{R}, Sacrifice this creature: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUINOUS_GREMLIN,
        "Ruinous Gremlin",
        "{R}",
        &["Gremlin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{R}, Sacrifice this creature: Destroy target artifact."),
    )
}
