use crate::helpers::*;
use crate::ids::MANA_CACHE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Mana Cache: At the beginning of each player's end step, put a charge counter on this enchantment for each untapped land that player controls.
// Remove a charge counter from this enchantment: Add {C}. Any player may activate this ability but only during their turn before the end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANA_CACHE, "Mana Cache", "{1}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("charge"),
                    count: count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .tapped(false)
                            .controlled_by(ControllerFilter::TriggeringPlayer),
                    ),
                },
            )
            .with_text("At the beginning of each player's end step, put a charge counter on this enchantment for each untapped land that player controls."),
        )
        // Rule 602.1b: "their turn" is the turn of the player activating it.
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            activator: Activator::AnyPlayer,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::before_end_step(),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 1,
                }],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
            )
        }))
}
