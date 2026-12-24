use crate::helpers::*;
use crate::ids::HELL_BENT_RAIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Hell-Bent Raider: First strike, haste
// Discard a card at random: This creature gains protection from white until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HELL_BENT_RAIDER, "Hell-Bent Raider", "{1}{R}{R}", &["Human", "Barbarian"], 2, 2)
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .with_ability(Ability::activated(vec![Cost::DiscardAtRandom], vec![], Effect::gain_ability(Objects::This, protection_from(Color::White))).with_text("Discard a card at random: This creature gains protection from white until end of turn."))
}
