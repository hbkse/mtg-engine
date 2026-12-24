use crate::helpers::*;
use crate::ids::TRADE_ROUTE_ENVOY;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};

// Trade Route Envoy: When this creature enters, draw a card if you control a creature with a counter on it. If you don't draw a card this way, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRADE_ROUTE_ENVOY,
        "Trade Route Envoy",
        "{3}{G}",
        &["Dog", "Soldier"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::when(
                you_control_one(creatures_you_control().with_any_counter()),
                Effect::draw(1),
            ),
            // Rule 614.6: a draw replaced by another effect never happened.
            Effect::when(
                Condition::Not(Box::new(Condition::Happened {
                    event: EventFilter::drew(Who::You),
                    window: Window::ThisResolution,
                })),
                plus_one_counter_on(Objects::This),
            ),
        ]))
        .with_text("When this creature enters, draw a card if you control a creature with a counter on it. If you don't draw a card this way, put a +1/+1 counter on this creature."),
    )
}
