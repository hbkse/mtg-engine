use crate::helpers::*;
use crate::ids::REBORN_HERO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Reborn Hero: Vigilance
// Threshold — As long as there are seven or more cards in your graveyard, this creature has "When this creature dies, you may pay {W}{W}. If you do, return this card to the battlefield under your control."
pub fn card() -> CardDefinition {
    CardDefinition::creature(REBORN_HERO, "Reborn Hero", "{2}{W}", &["Human", "Soldier"], 2, 2)
    .with_keywords(&[Keyword::Vigilance])
    // Rule 603.10a: it has the ability only if threshold held before it died.
    .with_ability(threshold_has(Ability::when_dies(Effect::PayOrElse { payer: PlayerRef::Controller, cost: mana_to_pay("{W}{W}"), then: Some(Box::new(Effect::put_onto_battlefield(Objects::This))), otherwise: None }).with_text("When this creature dies, you may pay {W}{W}. If you do, return this card to the battlefield under your control.")))
}
