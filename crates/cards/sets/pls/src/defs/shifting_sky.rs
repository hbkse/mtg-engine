use crate::helpers::*;
use crate::ids::SHIFTING_SKY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Shifting Sky: As this enchantment enters, choose a color.
// All nonland permanents are the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHIFTING_SKY, "Shifting Sky", "{2}{U}")
        // Rule 614.12a.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        // Rules 105.3, 613.1e.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: nonland_permanent(),
            changes: CharacteristicChanges {
                set_chosen_color: true,
                ..Default::default()
            },
        }))
}
