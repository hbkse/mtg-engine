use crate::helpers::*;
use crate::ids::TELEKINETIC_BONDS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Telekinetic Bonds: Whenever a player discards a card, you may pay {1}{U}. If you do, you may tap or untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TELEKINETIC_BONDS, "Telekinetic Bonds", "{2}{U}{U}{U}")
    .with_ability(Ability::triggered(Trigger::discards(Who::Any), vec![TargetSpec::object(ObjectFilter::permanent())], Effect::PayOrElse { payer: PlayerRef::Controller, cost: mana_to_pay("{1}{U}"), then: Some(Box::new(may(Effect::ChoiceOf(vec![Effect::Tap(Objects::Target(0)), Effect::Untap(Objects::Target(0))])))), otherwise: None }).with_text("Whenever a player discards a card, you may pay {1}{U}. If you do, you may tap or untap target permanent."))
}
