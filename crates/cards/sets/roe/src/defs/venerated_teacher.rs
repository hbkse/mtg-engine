use crate::ids::VENERATED_TEACHER;
use mtg_engine_core::ability::{Ability, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mechanics::level_up::level;
use mtg_engine_core::target::ObjectFilter;

// Venerated Teacher: When this creature enters, put two level counters on each creature you control with level up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERATED_TEACHER,
        "Venerated Teacher",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::PutCounters {
            on: Objects::Matching(
                ObjectFilter::creature()
                    .you_control()
                    .with_keyword_ability(KeywordAbility::LevelUp, true),
            ),
            counter: level(),
            count: Amount::Fixed(2),
        })
        .with_text(
            "When this creature enters, put two level counters on each creature you control with level up.",
        ),
    )
}
