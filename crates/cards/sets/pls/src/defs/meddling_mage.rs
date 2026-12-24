use crate::ids::MEDDLING_MAGE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Meddling Mage: As this creature enters, choose a nonland card name. Spells with the chosen name can't be cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEDDLING_MAGE,
        "Meddling Mage",
        "{W}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::NonlandCardName))
    .with_ability(Ability::Static(StaticAbility::CantBeCast {
        spells: ObjectFilter::spell().chosen_name(),
    }))
}
