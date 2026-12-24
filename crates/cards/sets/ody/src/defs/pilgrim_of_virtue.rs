use crate::helpers::*;
use crate::ids::PILGRIM_OF_VIRTUE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Pilgrim of Virtue: Protection from black
// {W}, Sacrifice this creature: The next time a black source of your choice would deal damage this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PILGRIM_OF_VIRTUE, "Pilgrim of Virtue", "{2}{W}", &["Human", "Cleric"], 1, 3)
    .with_ability(protection_from(Color::Black))
    // To whatever it would be dealt.
    .with_ability(Ability::activated(vec![mana("{W}"), Cost::SacrificeThis], vec![], shield_against_chosen_source(ObjectFilter::permanent().color(Color::Black))).with_text("{W}, Sacrifice this creature: The next time a black source of your choice would deal damage this turn, prevent that damage."))
}
