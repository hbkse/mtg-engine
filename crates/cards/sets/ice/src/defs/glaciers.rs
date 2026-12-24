use crate::helpers::ice_age::upkeep_or_sacrifice;
use crate::ids::GLACIERS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Glaciers: At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{U}.
// All Mountains are Plains.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLACIERS, "Glaciers", "{2}{W}{U}")
        .with_ability(upkeep_or_sacrifice("{W}{U}").with_text(
            "At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{U}.",
        ))
        .with_ability(
            // Rule 305.7.
            Ability::Static(StaticAbility::SetCharacteristics {
                filter: ObjectFilter::permanent().subtype("Mountain"),
                changes: CharacteristicChanges {
                    set_subtypes: Some(vec!["Plains".into()]),
                    ..Default::default()
                },
            }),
        )
}
