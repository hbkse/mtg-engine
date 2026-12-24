use crate::ids::MUZZLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Muzzle: Enchant creature
// Prevent all damage that would be dealt by enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MUZZLE, "Muzzle", "{1}{W}", ObjectFilter::creature()).with_ability(
        // Rule 615.1a: a prevention effect.
        Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: None,
            to: None,
            from: Some(ObjectFilter::attached()),
            to_player: None,
            amount: Default::default(),
        }),
    )
}
