use crate::helpers::*;
use crate::ids::VOW_OF_WILDNESS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vow of Wildness: Enchant creature
// Enchanted creature gets +3/+3, has trample, and can't attack you or planeswalkers you control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VOW_OF_WILDNESS,
        "Vow of Wildness",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Trample)),
    }))
    .with_ability(restricted(
        ObjectFilter::attached(),
        Restriction::cant_attack_player_or_planeswalkers(Who::You),
    ))
}
