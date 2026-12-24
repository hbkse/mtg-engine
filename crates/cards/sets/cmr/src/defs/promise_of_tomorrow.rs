use crate::helpers::*;
use crate::ids::PROMISE_OF_TOMORROW;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Promise of Tomorrow: Whenever a creature you control dies, exile it.
// At the beginning of each end step, if you control no creatures, sacrifice this enchantment and return all cards exiled with it to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PROMISE_OF_TOMORROW, "Promise of Tomorrow", "{2}{W}")
        .with_ability(
            // Rule 607.2a: exiled "with" this, for the ability below.
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                Effect::ExileWithSource(Objects::Triggering),
            )
            .with_text("Whenever a creature you control dies, exile it."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Not(Box::new(one_exists(creatures_you_control()))),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::PutOntoBattlefield {
                        what: Objects::ExiledWithThis,
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("At the beginning of each end step, if you control no creatures, sacrifice this enchantment and return all cards exiled with it to the battlefield under your control."),
        )
}
