use crate::helpers::*;
use crate::ids::SINISTER_MONOLITH;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Sinister Monolith: At the beginning of combat on your turn, each opponent loses 1 life and you gain 1 life.
// {T}, Pay 2 life, Sacrifice this artifact: Draw two cards. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SINISTER_MONOLITH, "Sinister Monolith", "{3}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                drain(1),
            )
            .with_text("At the beginning of combat on your turn, each opponent loses 1 life and you gain 1 life."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap, Cost::PayLife(2), Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{T}, Pay 2 life, Sacrifice this artifact: Draw two cards. Activate only as a sorcery."),
        )
}
