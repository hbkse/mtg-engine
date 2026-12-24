use crate::helpers::*;
use crate::ids::VOW_OF_FLIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vow of Flight: Enchant creature
// Enchanted creature gets +2/+2, has flying, and can't attack you or planeswalkers you control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VOW_OF_FLIGHT,
        "Vow of Flight",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Flying)),
    }))
    .with_ability(restricted(
        ObjectFilter::attached(),
        Restriction::cant_attack_player_or_planeswalkers(Who::You),
    ))
}
