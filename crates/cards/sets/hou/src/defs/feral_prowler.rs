use crate::ids::FERAL_PROWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Feral Prowler: When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FERAL_PROWLER, "Feral Prowler", "{1}{G}", &["Cat"], 1, 3).with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
}
