use crate::ids::YAVIMAYA_CRADLE_OF_GROWTH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Yavimaya, Cradle of Growth: Each land is a Forest in addition to its other land types.
pub fn card() -> CardDefinition {
    CardDefinition::land(YAVIMAYA_CRADLE_OF_GROWTH, "Yavimaya, Cradle of Growth")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Forest".into()],
                ..Default::default()
            },
        }))
}
