use crate::ids::LAVASPUR_BOOTS;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lavaspur Boots: Equipped creature gets +1/+0 and has haste and ward {1}. (Whenever it becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LAVASPUR_BOOTS, "Lavaspur Boots", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{1}", 0)),
        }))
}
