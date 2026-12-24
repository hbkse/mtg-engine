use crate::ids::OLIVIAS_MIDNIGHT_AMBUSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Olivia's Midnight Ambush: Target creature gets -2/-2 until end of turn. If it's night, that creature gets -13/-13 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        OLIVIAS_MIDNIGHT_AMBUSH,
        "Olivia's Midnight Ambush",
        "{1}{B}",
    )
    .spell(
        vec![TargetSpec::creature()],
        // Rule 732.1: "if it's night".
        Effect::If {
            condition: Condition::is_night(),
            then: Box::new(Effect::pump(0, -13, -13)),
            otherwise: Some(Box::new(Effect::pump(0, -2, -2))),
        },
    )
}
