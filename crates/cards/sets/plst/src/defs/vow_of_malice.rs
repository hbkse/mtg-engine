use crate::helpers::*;
use crate::ids::VOW_OF_MALICE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vow of Malice: Enchant creature
// Enchanted creature gets +2/+2, has intimidate, and can't attack you or planeswalkers you control. (A creature with intimidate can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VOW_OF_MALICE,
        "Vow of Malice",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Intimidate)),
    }))
    .with_ability(restricted(
        ObjectFilter::attached(),
        Restriction::cant_attack_player_or_planeswalkers(Who::You),
    ))
}
