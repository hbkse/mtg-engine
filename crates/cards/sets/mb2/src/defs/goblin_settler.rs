use crate::ids::GOBLIN_SETTLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Settler: When this creature enters, destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SETTLER,
        "Goblin Settler",
        "{3}{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target land."),
    )
}
