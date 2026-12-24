use crate::helpers::*;
use crate::ids::KROSAN_AVENGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Krosan Avenger: Trample
// Threshold — {1}{G}: Regenerate this creature. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KROSAN_AVENGER, "Krosan Avenger", "{2}{G}", &["Human", "Druid"], 3, 1)
    .with_keywords(&[Keyword::Trample])
    .with_ability(threshold_activated(vec![mana("{1}{G}")], vec![], Effect::regenerate(Objects::This)).with_text("Threshold — {1}{G}: Regenerate this creature. Activate only if there are seven or more cards in your graveyard."))
}
