use crate::ids::FIRE_SNAKE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fire Snake: When this creature dies, destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIRE_SNAKE, "Fire Snake", "{4}{R}", &["Snake"], 3, 1).with_ability(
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
