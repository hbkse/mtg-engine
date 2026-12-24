use crate::helpers::*;
use crate::ids::IVY_SEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Ivy Seer: {2}{G}, {T}: Reveal any number of green cards in your hand. Target creature gets +X/+X until end of turn, where X is the number of cards revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IVY_SEER, "Ivy Seer", "{3}{G}", &["Elf", "Wizard"], 1, 1)
.with_ability(Ability::activated(vec![mana("{2}{G}"), Cost::Tap], vec![TargetSpec::creature()], Effect::seq(vec![reveal_any_number(cards_of(Color::Green)), Effect::Pump { what: Objects::Target(0), power: cards_revealed(), toughness: cards_revealed() }])).with_text("{2}{G}, {T}: Reveal any number of green cards in your hand. Target creature gets +X/+X until end of turn, where X is the number of cards revealed this way."))
}
