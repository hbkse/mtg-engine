use crate::ids::SUPER_STRENGTH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Super Strength: Enchant creature
// Enchanted creature gets +4/+4 and has trample and ward {1}. (Whenever enchanted creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SUPER_STRENGTH,
        "Super Strength",
        "{4}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ward("{1}", 0)),
    }))
}
