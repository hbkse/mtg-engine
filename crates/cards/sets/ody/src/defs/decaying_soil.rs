use crate::helpers::*;
use crate::ids::DECAYING_SOIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Decaying Soil: At the beginning of your upkeep, exile a card from your graveyard.
// Threshold — As long as there are seven or more cards in your graveyard, this enchantment has "Whenever a nontoken creature is put into your graveyard from the battlefield, you may pay {1}. If you do, return that card to your hand."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DECAYING_SOIL, "Decaying Soil", "{1}{B}{B}")
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], exile_from_graveyard(PlayerRef::Controller, 1)).with_text("At the beginning of your upkeep, exile a card from your graveyard."))
    // Rule 603.10a: it has the ability only if threshold held before the
    // creature went to the graveyard.
    .with_ability(threshold_has(Ability::triggered(Trigger::put_into_graveyard_from(ObjectFilter::creature().token(false).you_own(), FilterZone::Battlefield), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: mana_to_pay("{1}"), then: Some(Box::new(Effect::ReturnToHand(Objects::Triggering))), otherwise: None }).with_text("Whenever a nontoken creature is put into your graveyard from the battlefield, you may pay {1}. If you do, return that card to your hand.")))
}
