use crate::ids::PHANTASMAL_TERRAIN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Phantasmal Terrain: Enchant land
// As this Aura enters, choose a basic land type.
// Enchanted land is the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PHANTASMAL_TERRAIN,
        "Phantasmal Terrain",
        "{U}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::BasicLandType))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_chosen_type: true,
            ..Default::default()
        },
    }))
}
