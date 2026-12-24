use crate::ids::ELECTRYTE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Electryte: Whenever this creature deals combat damage to defending player, it deals damage equal to its power to each blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELECTRYTE, "Electryte", "{3}{R}{R}", &["Trilobite", "Beast"], 3, 3)
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Player(Who::Opponent)), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Each(ObjectFilter::creature().is_blocking()), amount: Amount::Quantity { of: Objects::This, what: Quantity::Power } }).with_text("Whenever this creature deals combat damage to defending player, it deals damage equal to its power to each blocking creature."))
}
