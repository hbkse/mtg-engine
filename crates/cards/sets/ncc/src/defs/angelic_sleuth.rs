use crate::ids::ANGELIC_SLEUTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Angelic Sleuth: Flying
// Whenever another permanent you control leaves the battlefield, if it had counters on it, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_SLEUTH,
        "Angelic Sleuth",
        "{2}{W}",
        &["Angel", "Advisor"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::leaves_battlefield(ObjectFilter::permanent().you_control().other()),
            // Rule 122.8: as it last existed.
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_any_counter(),
            },
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever another permanent you control leaves the battlefield, if it had counters on it, investigate."),
    )
}
