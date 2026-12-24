use crate::helpers::*;
use crate::ids::WAY_OF_THE_MENTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Way of the Mentor: When Way of the Mentor enters, empower Jace 5. (...)
// Whenever you gain life, put a loyalty counter on each planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAY_OF_THE_MENTOR, "Way of the Mentor", "{2}{W}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::empower_jace(5))
                .with_text("When Way of the Mentor enters, empower Jace 5."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(planeswalkers_you_control()),
                    counter: CounterKind::Loyalty,
                    count: Amount::Fixed(1),
                },
            )
            .with_text(
                "Whenever you gain life, put a loyalty counter on each planeswalker you control.",
            ),
        )
}
