use crate::ids::MARAUDING_SPHINX;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Vigilance},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Marauding Sphinx: Flying, vigilance, ward {2}
// Whenever you commit a crime, surveil 2. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARAUDING_SPHINX,
        "Marauding Sphinx",
        "{3}{U}{U}",
        &["Sphinx", "Rogue"],
        3,
        5,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        // Rule 700.13.
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            Effect::surveil(2),
        )
        .with_text(
            "Whenever you commit a crime, surveil 2. This ability triggers only once each turn.",
        ),
    )
}
