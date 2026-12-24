use crate::ids::COLOSSUS_HAMMER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Colossus Hammer: Equipped creature gets +10/+10 and loses flying.
// Equip {8} ({8}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(COLOSSUS_HAMMER, "Colossus Hammer", "{1}", "{8}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 10, 10))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                lose_keywords: vec![Flying],
                ..Default::default()
            },
        }))
}
