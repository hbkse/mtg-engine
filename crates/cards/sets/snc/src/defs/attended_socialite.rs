use crate::helpers::*;
use crate::ids::ATTENDED_SOCIALITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Attended Socialite: Alliance — Whenever another creature you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATTENDED_SOCIALITE,
        "Attended Socialite",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::pump_self(1, 1))
            .with_text("Alliance — Whenever another creature you control enters, this creature gets +1/+1 until end of turn."),
    )
}
