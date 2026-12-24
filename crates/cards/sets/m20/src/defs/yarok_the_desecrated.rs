use crate::ids::YAROK_THE_DESECRATED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Yarok, the Desecrated: Deathtouch, lifelink
// If a permanent entering causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAROK_THE_DESECRATED,
        "Yarok, the Desecrated",
        "{2}{B}{G}{U}",
        &["Elemental", "Horror"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    // Rule 603.2d.
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::permanent().you_control(),
        cause: Some(EventFilter::enters(ObjectFilter::permanent())),
    }))
}
