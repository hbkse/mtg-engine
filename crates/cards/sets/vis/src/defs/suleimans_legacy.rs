use crate::ids::SULEIMANS_LEGACY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Suleiman's Legacy: When this enchantment enters, destroy all Djinns and Efreets. They can't be regenerated.
// Whenever a Djinn or Efreet enters, destroy it. It can't be regenerated.
pub fn card() -> CardDefinition {
    let djinn_or_efreet = || ObjectFilter::permanent().subtype("Djinn").subtype("Efreet");
    CardDefinition::enchantment(SULEIMANS_LEGACY, "Suleiman's Legacy", "{R}{W}")
        .with_ability(
            Ability::when_enters(Effect::destroy_no_regeneration(Objects::Matching(
                djinn_or_efreet(),
            )))
            .with_text("When this enchantment enters, destroy all Djinns and Efreets. They can't be regenerated."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(djinn_or_efreet()),
                vec![],
                Effect::destroy_no_regeneration(Objects::Triggering),
            )
            .with_text("Whenever a Djinn or Efreet enters, destroy it. It can't be regenerated."),
        )
}
