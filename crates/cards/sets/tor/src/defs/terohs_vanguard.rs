use crate::helpers::*;
use crate::ids::TEROHS_VANGUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Teroh's Vanguard: Flash
// Threshold — As long as there are seven or more cards in your graveyard, this creature has "When this creature enters, creatures you control gain protection from black until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEROHS_VANGUARD, "Teroh's Vanguard", "{3}{W}", &["Human", "Nomad"], 2, 3)
    .with_keywords(&[Keyword::Flash])
    .with_ability(threshold_has(Ability::when_enters(Effect::gain_ability(Objects::Matching(creatures_you_control()), protection_from(Color::Black))).with_text("When this creature enters, creatures you control gain protection from black until end of turn.")))
}
