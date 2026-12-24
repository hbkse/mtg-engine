use crate::ids::WINGED_BOOTS;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Winged Boots: Equipped creature has flying and ward {4}. (Whenever equipped creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WINGED_BOOTS, "Winged Boots", "{1}{U}", "{1}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{4}", 0)),
        }))
}
