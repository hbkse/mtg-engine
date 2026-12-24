use crate::helpers::*;
use crate::ids::GRANDMOTHER_SENGIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Grandmother Sengir: {1}{B}, {T}: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRANDMOTHER_SENGIR,
        "Grandmother Sengir",
        "{4}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), -1, -1),
        )
        .with_text("{1}{B}, {T}: Target creature gets -1/-1 until end of turn."),
    )
}
