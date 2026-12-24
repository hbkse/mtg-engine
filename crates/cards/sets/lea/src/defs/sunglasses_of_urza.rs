use crate::ids::SUNGLASSES_OF_URZA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Sunglasses of Urza: You may spend white mana as though it were red mana.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUNGLASSES_OF_URZA, "Sunglasses of Urza", "{3}").with_ability(
        // Rule 609.4b.
        Ability::Static(StaticAbility::spend_mana_as_though(
            Some(Color::White),
            Some(Color::Red),
        )),
    )
}
