use crate::ids::TAJURU_PRESERVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Tajuru Preserver: Spells and abilities your opponents control can't cause you to sacrifice permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJURU_PRESERVER,
        "Tajuru Preserver",
        "{1}{G}",
        &["Elf", "Shaman"],
        2,
        1,
    )
    // Rule 101.2.
    .with_ability(Ability::Static(StaticAbility::opponents_cant_cause_you_to(
        false, true,
    )))
}
