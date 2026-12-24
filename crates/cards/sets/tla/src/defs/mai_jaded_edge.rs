use crate::helpers::*;
use crate::ids::MAI_JADED_EDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Mai, Jaded Edge: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Exhaust — {3}: Put a double strike counter on Mai. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAI_JADED_EDGE,
        "Mai, Jaded Edge",
        "{1}{R}",
        &["Human", "Noble"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::exhaust(
            vec![mana("{3}")],
            vec![],
            // Rule 122.1b: a keyword counter.
            put_counters(Objects::This, named("double strike"), 1),
            false,
        )
        .with_text("Exhaust — {3}: Put a double strike counter on Mai."),
    )
}
