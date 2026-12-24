use crate::helpers::*;
use crate::ids::PILGRIM_OF_JUSTICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Pilgrim of Justice: Protection from red
// {W}, Sacrifice this creature: The next time a red source of your choice would deal damage this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PILGRIM_OF_JUSTICE, "Pilgrim of Justice", "{2}{W}", &["Human", "Cleric"], 1, 3)
    .with_ability(protection_from(Color::Red))
    // To whatever it would be dealt.
    .with_ability(Ability::activated(vec![mana("{W}"), Cost::SacrificeThis], vec![], shield_against_chosen_source(ObjectFilter::permanent().color(Color::Red))).with_text("{W}, Sacrifice this creature: The next time a red source of your choice would deal damage this turn, prevent that damage."))
}
