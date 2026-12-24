use crate::helpers::*;
use crate::ids::JASMINE_SEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Jasmine Seer: {2}{W}, {T}: Reveal any number of white cards in your hand. You gain 2 life for each card revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JASMINE_SEER, "Jasmine Seer", "{3}{W}", &["Human", "Wizard"], 1, 1)
.with_ability(Ability::activated(vec![mana("{2}{W}"), Cost::Tap], vec![], Effect::seq(vec![reveal_any_number(cards_of(Color::White)), Effect::GainLife { player: PlayerRef::Controller, amount: Amount::Scaled(Box::new(cards_revealed()), 2) }])).with_text("{2}{W}, {T}: Reveal any number of white cards in your hand. You gain 2 life for each card revealed this way."))
}
