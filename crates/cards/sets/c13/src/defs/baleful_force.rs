use crate::helpers::*;
use crate::ids::BALEFUL_FORCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Baleful Force: At the beginning of each upkeep, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALEFUL_FORCE,
        "Baleful Force",
        "{5}{B}{B}{B}",
        &["Elemental"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("At the beginning of each upkeep, you draw a card and you lose 1 life."),
    )
}
