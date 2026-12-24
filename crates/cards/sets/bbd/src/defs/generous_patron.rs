use crate::helpers::opponents_creature;
use crate::ids::GENEROUS_PATRON;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};

// Generous Patron: When this creature enters, support 2. (Put a +1/+1 counter on each of up to two other target creatures.)
// Whenever you put one or more counters on a creature you don't control, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENEROUS_PATRON,
        "Generous Patron",
        "{2}{G}",
        &["Elf", "Advisor"],
        1,
        4,
    )
    // Rule 701.41a.
    .with_ability(Ability::support_on_enter(2))
    // Rule 603.2c: once for each creature.
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMoreOnEach(
                EventFilter::new(EventKind::CountersPut)
                    .object(opponents_creature())
                    .by(Who::You),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever you put one or more counters on a creature you don't control, draw a card.",
        ),
    )
}
