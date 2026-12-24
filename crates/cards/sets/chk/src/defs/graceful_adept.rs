use crate::ids::GRACEFUL_ADEPT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;

// Graceful Adept: You have no maximum hand size.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRACEFUL_ADEPT,
        "Graceful Adept",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
}
