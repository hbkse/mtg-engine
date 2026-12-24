use crate::helpers::*;
use crate::ids::COPPER_GNOMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Copper Gnomes: {4}, Sacrifice this creature: You may put an artifact card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COPPER_GNOMES, "Copper Gnomes", "{2}", &["Gnome"], 1, 1).also_type(CardType::Artifact)
.with_ability(Ability::activated(vec![mana("{4}"), Cost::SacrificeThis], vec![], Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Controller), filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact), min: 0, max: 1, destination: CardDestination::Battlefield, rest: RestDestination::Stay, together: vec![] }).with_text("{4}, Sacrifice this creature: You may put an artifact card from your hand onto the battlefield."))
}
