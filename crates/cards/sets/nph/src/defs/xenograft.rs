use crate::helpers::*;
use crate::ids::XENOGRAFT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Xenograft: As this enchantment enters, choose a creature type.
// Each creature you control is the chosen type in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(XENOGRAFT, "Xenograft", "{4}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        // Rules 205.3m, 613.1d.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: creatures_you_control(),
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        }))
}
