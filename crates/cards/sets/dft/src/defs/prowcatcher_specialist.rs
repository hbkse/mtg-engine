use crate::helpers::*;
use crate::ids::PROWCATCHER_SPECIALIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Prowcatcher Specialist: Haste
// Exhaust — {3}{R}: Put two +1/+1 counters on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWCATCHER_SPECIALIST,
        "Prowcatcher Specialist",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::exhaust(
            vec![mana("{3}{R}")],
            vec![],
            Effect::plus_one_counters_on_self(2),
            false,
        )
        .with_text("Exhaust — {3}{R}: Put two +1/+1 counters on this creature."),
    )
}
