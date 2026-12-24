use crate::ids::STORAGE_MATRIX;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Storage Matrix: As long as this artifact is untapped, each player chooses artifact, creature, or land during their untap step. That player can untap only permanents of the chosen type this step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STORAGE_MATRIX, "Storage Matrix", "{3}").with_ability(
        Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(false),
            },
            // Rule 502.3: the choice is part of the untap step's decision.
            StaticAbility::UntapOnlyChosenType {
                who: Who::Any,
                types: vec![CardType::Artifact, CardType::Creature, CardType::Land],
            },
        ),
    )
}
