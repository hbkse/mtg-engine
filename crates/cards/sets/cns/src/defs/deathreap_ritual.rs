use crate::helpers::*;
use crate::ids::DEATHREAP_RITUAL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::turn::Step;

// Deathreap Ritual: Morbid — At the beginning of each end step, if a creature died this turn, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATHREAP_RITUAL, "Deathreap Ritual", "{2}{B}{G}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::creature_died_this_turn(),
            vec![],
            may(Effect::draw(1)),
        )
        .with_text("Morbid — At the beginning of each end step, if a creature died this turn, you may draw a card."),
    )
}
