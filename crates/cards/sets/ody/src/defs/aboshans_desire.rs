use crate::helpers::*;
use crate::ids::ABOSHANS_DESIRE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Aboshan's Desire: Enchant creature
// Enchanted creature has flying.
// Threshold — Enchanted creature has shroud as long as there are seven or more cards in your graveyard. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ABOSHANS_DESIRE,
        "Aboshan's Desire",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(attached_has(Ability::Keyword(Keyword::Flying)))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        },
    ))
}
