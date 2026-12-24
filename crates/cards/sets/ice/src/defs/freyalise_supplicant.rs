use crate::helpers::*;
use crate::ids::FREYALISE_SUPPLICANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Freyalise Supplicant: {T}, Sacrifice a red or white creature: This creature deals damage to any target equal to half the sacrificed creature's power, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FREYALISE_SUPPLICANT,"Freyalise Supplicant","{1}{G}",&["Human","Cleric"],1,1)
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control().color(Color::Red).color(Color::White))], vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::Half { of: Box::new(Amount::Quantity { of: Objects::PermanentsPaidForCost, what: Quantity::Power }), round_up: false } }).with_text("{T}, Sacrifice a red or white creature: This creature deals damage to any target equal to half the sacrificed creature's power, rounded down."))
}
