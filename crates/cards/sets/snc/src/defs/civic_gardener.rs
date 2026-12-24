use crate::ids::CIVIC_GARDENER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Civic Gardener: Whenever this creature attacks, untap target creature or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CIVIC_GARDENER,
        "Civic Gardener",
        "{1}{G}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, untap target creature or land."),
    )
}
