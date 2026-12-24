use crate::helpers::*;
use crate::ids::ICATIAN_PRIEST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Icatian Priest: {1}{W}{W}: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICATIAN_PRIEST,
        "Icatian Priest",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{W}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{1}{W}{W}: Target creature gets +1/+1 until end of turn."),
    )
}
