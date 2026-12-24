use crate::helpers::*;
use crate::ids::QUILL_BLADE_LAUREATE_TWOFOLD_INTENT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Quill-Blade Laureate: Double strike
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Twofold Intent: Target creature gets +1/+0 and gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUILL_BLADE_LAUREATE_TWOFOLD_INTENT,
        "Quill-Blade Laureate",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(
            QUILL_BLADE_LAUREATE_TWOFOLD_INTENT,
            "Twofold Intent",
            "{1}{W}",
        )
        .spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 1, 0, DoubleStrike),
        ),
    )
}
