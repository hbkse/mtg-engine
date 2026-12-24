use crate::helpers::*;
use crate::ids::RECKLESS_REVELER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reckless Reveler: {R}, Sacrifice this creature: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_REVELER,
        "Reckless Reveler",
        "{1}{R}",
        &["Satyr"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{R}, Sacrifice this creature: Destroy target artifact."),
    )
}
