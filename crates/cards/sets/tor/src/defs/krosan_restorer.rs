use crate::helpers::*;
use crate::ids::KROSAN_RESTORER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Krosan Restorer: {T}: Untap target land.
// Threshold — {T}: Untap up to three target lands. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KROSAN_RESTORER, "Krosan Restorer", "{2}{G}", &["Human", "Druid"], 1, 2)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![target_land()], Effect::Untap(Objects::Target(0))).with_text("{T}: Untap target land."))
    .with_ability(threshold_activated(vec![Cost::Tap], vec![target_land().up_to(Amount::Fixed(3))], Effect::Untap(Objects::EachTarget)).with_text("Threshold — {T}: Untap up to three target lands. Activate only if there are seven or more cards in your graveyard."))
}
