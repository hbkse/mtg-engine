use crate::helpers::*;
use crate::ids::BLANKET_OF_NIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Blanket of Night: Each land is a Swamp in addition to its other land types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLANKET_OF_NIGHT, "Blanket of Night", "{1}{B}{B}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                add_subtypes: strings(&["Swamp"]),
                ..Default::default()
            },
        }),
    )
}
