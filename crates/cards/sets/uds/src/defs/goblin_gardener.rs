use crate::ids::GOBLIN_GARDENER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Gardener: When this creature dies, destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_GARDENER,
        "Goblin Gardener",
        "{3}{R}",
        &["Goblin"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature dies, destroy target land."),
    )
}
