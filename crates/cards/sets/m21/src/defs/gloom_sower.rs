use crate::helpers::*;
use crate::ids::GLOOM_SOWER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Gloom Sower: Whenever this creature becomes blocked by a creature, that creature's controller loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOOM_SOWER,
        "Gloom Sower",
        "{5}{B}{B}",
        &["Horror"],
        8,
        6,
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3d.
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::seq(vec![
                lose(2, PlayerRef::ControllerOf(That::Triggering)),
                Effect::gain_life(2),
            ]),
        )
        .with_text("Whenever this creature becomes blocked by a creature, that creature's controller loses 2 life and you gain 2 life."),
    )
}
