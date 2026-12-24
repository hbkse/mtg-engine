use crate::ids::DEFANG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Defang: Enchant creature
// Prevent all damage that would be dealt by enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DEFANG, "Defang", "{1}{W}", ObjectFilter::creature()).with_ability(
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
