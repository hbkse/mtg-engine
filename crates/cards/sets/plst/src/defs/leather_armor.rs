use crate::ids::LEATHER_ARMOR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leather Armor: Equipped creature gets +0/+1 and has ward {1}.
// Equip {0}. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEATHER_ARMOR, "Leather Armor", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{1}", 0)),
        }))
        .with_ability(Ability::equip_with(
            vec![Cost::Mana(crate::helpers::cost("{0}"))],
            "{0}",
            true,
        ))
}
