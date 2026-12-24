use crate::helpers::*;
use crate::ids::HULKBUSTER_ARMOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Hulkbuster Armor: Equipped creature has base power and toughness 9/9 and has flying.
// Equip Hero {3}
// Equip {6}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HULKBUSTER_ARMOR, "Hulkbuster Armor", "{4}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_base_pt: Some((9, 9)),
                add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                ..Default::default()
            },
        }))
        .with_ability(Ability::EquipQuality {
            cost: cost("{3}"),
            filter: ObjectFilter::creature().subtype("Hero"),
        })
        .with_ability(Ability::equip("{6}"))
}
