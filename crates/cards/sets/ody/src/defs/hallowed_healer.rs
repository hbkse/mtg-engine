use crate::helpers::*;
use crate::ids::HALLOWED_HEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Hallowed Healer: {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// Threshold — {T}: Prevent the next 4 damage that would be dealt to any target this turn. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALLOWED_HEALER, "Hallowed Healer", "{2}{W}", &["Human", "Cleric"], 1, 1)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::any_target()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(2))).with_text("{T}: Prevent the next 2 damage that would be dealt to any target this turn."))
    .with_ability(threshold_activated(vec![Cost::Tap], vec![TargetSpec::any_target()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(4))).with_text("Threshold — {T}: Prevent the next 4 damage that would be dealt to any target this turn. Activate only if there are seven or more cards in your graveyard."))
}
