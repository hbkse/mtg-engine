use crate::helpers::*;
use crate::ids::INSPIRED_TETHERMAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Inspired Tethermage: Whenever you put one or more loyalty counters on a planeswalker, put a +1/+1 counter on this creature.
// {6}: Empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRED_TETHERMAGE,
        "Inspired Tethermage",
        "{2}{G}",
        &["Elf", "Warrior"],
        3,
        2,
    )
    .with_ability(
        // Rule 122.6a: only counters you put, on any planeswalker.
        Ability::triggered(
            Trigger::counters_put(planeswalker(), CounterKind::Loyalty, Who::You),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever you put one or more loyalty counters on a planeswalker, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{6}")], vec![], Effect::empower_jace(2))
            .with_text("{6}: Empower Jace 2."),
    )
}
