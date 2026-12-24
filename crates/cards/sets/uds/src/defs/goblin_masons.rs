use crate::ids::GOBLIN_MASONS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Masons: When this creature dies, destroy target Wall.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_MASONS, "Goblin Masons", "{1}{R}", &["Goblin"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Wall"),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature dies, destroy target Wall."),
        )
}
