use crate::helpers::*;
use crate::ids::SETESSAN_SKIRMISHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Setessan Skirmisher: Constellation — Whenever an enchantment you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETESSAN_SKIRMISHER,
        "Setessan Skirmisher",
        "{1}{G}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(constellation(), vec![], Effect::pump_self(1, 1))
            .with_text("Constellation — Whenever an enchantment you control enters, this creature gets +1/+1 until end of turn."),
    )
}
