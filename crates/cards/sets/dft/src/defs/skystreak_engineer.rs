use crate::helpers::*;
use crate::ids::SKYSTREAK_ENGINEER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Skystreak Engineer: Flying
// Exhaust — {4}{U}: Put two +1/+1 counters on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSTREAK_ENGINEER,
        "Skystreak Engineer",
        "{1}{U}",
        &["Human", "Pilot"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{4}{U}"))],
            vec![],
            Effect::plus_one_counters_on_self(2),
            false,
        )
        .with_text("Exhaust — {4}{U}: Put two +1/+1 counters on this creature."),
    )
}
