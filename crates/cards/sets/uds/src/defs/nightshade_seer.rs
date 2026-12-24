use crate::helpers::*;
use crate::ids::NIGHTSHADE_SEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Nightshade Seer: {2}{B}, {T}: Reveal any number of black cards in your hand. Target creature gets -X/-X until end of turn, where X is the number of cards revealed this way.
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(cards_revealed()), -1);
    CardDefinition::creature(NIGHTSHADE_SEER, "Nightshade Seer", "{3}{B}", &["Human", "Wizard"], 1, 1)
.with_ability(Ability::activated(vec![mana("{2}{B}"), Cost::Tap], vec![TargetSpec::creature()], Effect::seq(vec![reveal_any_number(cards_of(Color::Black)), Effect::Pump { what: Objects::Target(0), power: x(), toughness: x() }])).with_text("{2}{B}, {T}: Reveal any number of black cards in your hand. Target creature gets -X/-X until end of turn, where X is the number of cards revealed this way."))
}
