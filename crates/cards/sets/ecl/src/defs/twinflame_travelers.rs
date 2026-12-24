use crate::ids::TWINFLAME_TRAVELERS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Twinflame Travelers: Flying
// If a triggered ability of another Elemental you control triggers, it triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINFLAME_TRAVELERS,
        "Twinflame Travelers",
        "{2}{U}{R}",
        &["Elemental", "Sorcerer"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    // Rule 603.2d.
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::permanent()
            .you_control()
            .subtype("Elemental")
            .other(),
        cause: None,
    }))
}
