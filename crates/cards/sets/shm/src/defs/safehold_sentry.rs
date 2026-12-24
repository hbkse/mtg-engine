use crate::helpers::*;
use crate::ids::SAFEHOLD_SENTRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Safehold Sentry: {2}{W}, {Q}: This creature gets +0/+2 until end of turn. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAFEHOLD_SENTRY,
        "Safehold Sentry",
        "{1}{W}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Untap],
            vec![],
            Effect::pump_self(0, 2),
        )
        .with_text("{2}{W}, {Q}: This creature gets +0/+2 until end of turn."),
    )
}
