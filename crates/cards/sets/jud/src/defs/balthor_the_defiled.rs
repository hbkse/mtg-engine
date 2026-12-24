use crate::helpers::*;
use crate::ids::BALTHOR_THE_DEFILED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Balthor the Defiled: Minion creatures get +1/+1.
// {B}{B}{B}, Exile Balthor: Each player returns all black and all red creature cards from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALTHOR_THE_DEFILED, "Balthor the Defiled", "{2}{B}{B}", &["Zombie", "Dwarf"], 2, 2)
    .legendary()
    .with_ability(Ability::anthem(ObjectFilter::creature().subtype("Minion"), 1, 1))
    .with_ability(Ability::activated(vec![mana("{B}{B}{B}"), Cost::ExileThis], vec![], Effect::PutOntoBattlefield { what: Objects::Matching(ObjectFilter::card_in_graveyard().with_type(CardType::Creature).with(Predicate::Color(vec![Color::Black, Color::Red]))), owner_controls: true, under: None, attached_to: None, tapped: false, counters: vec![] }).with_text("{B}{B}{B}, Exile Balthor: Each player returns all black and all red creature cards from their graveyard to the battlefield."))
}
