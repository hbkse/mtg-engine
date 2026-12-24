use crate::ids::MYSTIC_DECREE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Mystic Decree: All creatures lose flying and islandwalk.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MYSTIC_DECREE, "Mystic Decree", "{2}{U}{U}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_keywords: vec![Keyword::Flying, Keyword::Islandwalk],
                ..Default::default()
            },
        }))
}
