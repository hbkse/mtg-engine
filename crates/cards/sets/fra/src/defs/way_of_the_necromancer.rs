use crate::helpers::*;
use crate::ids::WAY_OF_THE_NECROMANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Way of the Necromancer: When Way of the Necromancer enters, empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.") Whenever a creature you control dies, put a loyalty counter on each planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        WAY_OF_THE_NECROMANCER,
        "Way of the Necromancer",
        "{1}{B}",
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::empower_jace(2))
            .with_text("When Way of the Necromancer enters, empower Jace 2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control()),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(planeswalkers_you_control()),
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature you control dies, put a loyalty counter on each planeswalker you control."),
    )
}
