use crate::ids::MAGEBANE_ARMOR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Magebane Armor: Equipped creature gets +2/+4 and loses flying.
// Prevent all noncombat damage that would be dealt to equipped creature.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MAGEBANE_ARMOR, "Magebane Armor", "{3}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 4))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                lose_keywords: vec![Flying],
                ..Default::default()
            },
        }))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: Some(false),
            to: Some(ObjectFilter::attached()),
            from: None,
            to_player: None,
            amount: Default::default(),
        }))
}
