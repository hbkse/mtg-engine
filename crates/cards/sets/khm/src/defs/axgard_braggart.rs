use crate::helpers::*;
use crate::ids::AXGARD_BRAGGART;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Axgard Braggart: Boast — {1}{W}: Untap this creature. Put a +1/+1 counter on it. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AXGARD_BRAGGART,
        "Axgard Braggart",
        "{3}{W}",
        &["Dwarf", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{1}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::This),
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
            ]),
        )
        .with_text("Boast — {1}{W}: Untap this creature. Put a +1/+1 counter on it."),
    )
}
