use crate::helpers::*;
use crate::ids::OATH_OF_CHANDRA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Oath of Chandra: When Oath of Chandra enters, it deals 3 damage to target creature an opponent controls.
// At the beginning of each end step, if a planeswalker entered the battlefield under your control this turn, Oath of Chandra deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_CHANDRA, "Oath of Chandra", "{1}{R}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::damage(3, 0),
            )
            .with_text("When Oath of Chandra enters, it deals 3 damage to target creature an opponent controls."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Happened {
                    event: EventFilter::enters(planeswalkers_you_control()),
                    window: Window::ThisTurn,
                },
                vec![],
                damage_each_opponent(2),
            )
            .with_text("At the beginning of each end step, if a planeswalker entered the battlefield under your control this turn, Oath of Chandra deals 2 damage to each opponent."),
        )
}
