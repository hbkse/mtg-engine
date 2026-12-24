use crate::ids::FOUR_KNOCKS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Four Knocks: Vanishing 4 (This enchantment enters with four time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// At the beginning of your first main phase, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FOUR_KNOCKS, "Four Knocks", "{2}{W}")
        .vanishing(Some(4))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your first main phase, draw a card."),
        )
}
