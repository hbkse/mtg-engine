use crate::ids::TATTERED_RATTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tattered Ratter: Whenever a Rat you control becomes blocked, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATTERED_RATTER,
        "Tattered Ratter",
        "{1}{R}",
        &["Human", "Peasant"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3c: once when the Rat becomes blocked.
            Trigger::BecomesBlocked {
                what: ObjectFilter::permanent().subtype("Rat").you_control(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::pump(Objects::Triggering, 2, 0),
        )
        .with_text("Whenever a Rat you control becomes blocked, it gets +2/+0 until end of turn."),
    )
}
