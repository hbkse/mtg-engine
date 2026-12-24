use crate::helpers::*;
use crate::ids::MIKEY_LEO_CHAOS_ORDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};

// Mikey & Leo, Chaos & Order: Whenever you put a counter on a creature you control, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIKEY_LEO_CHAOS_ORDER,
        "Mikey & Leo, Chaos & Order",
        "{G/W}{G/W}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::On(
                EventFilter::new(EventKind::CountersPut)
                    .object(creatures_you_control())
                    .by(Who::You),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you put a counter on a creature you control, draw a card. This ability triggers only once each turn."),
    )
}
