use crate::helpers::*;
use crate::ids::RESILIENT_WANDERER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Resilient Wanderer: First strike
// Discard a card: This creature gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RESILIENT_WANDERER, "Resilient Wanderer", "{2}{W}{W}", &["Human", "Nomad"], 2, 3)
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::activated(vec![Cost::DiscardCard], vec![], gains_protection_from_chosen_color(Objects::This)).with_text("Discard a card: This creature gains protection from the color of your choice until end of turn."))
}
