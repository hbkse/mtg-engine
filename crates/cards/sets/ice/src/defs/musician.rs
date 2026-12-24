use crate::helpers::*;
use crate::ids::MUSICIAN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Musician: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// {T}: Put a music counter on target creature. If it doesn't have "At the beginning of your upkeep, destroy this creature unless you pay {1} for each music counter on it," it gains that ability.
pub fn card() -> CardDefinition {
    let price = Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::ManaAmount { amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("music")) } }, then: None, otherwise: Some(Box::new(Effect::Destroy(Objects::This))) }).with_text("At the beginning of your upkeep, destroy this creature unless you pay {1} for each music counter on it.");
    CardDefinition::creature(MUSICIAN,"Musician","{2}{U}",&["Human","Wizard"],1,3)
.with_ability(Ability::cumulative_upkeep("{1}"))
.with_ability(
// Rule 611.2a: it lasts. Losing the ability first leaves a creature that had it with exactly one.
Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::seq(vec![put_counters(Objects::Target(0), named("music"), 1), Effect::Continuous { what: Objects::Target(0), kind: ContinuousEffectKind::Characteristics(CharacteristicChanges { lose_abilities: vec![price.clone()], ..Default::default() }), until_end_of_turn: false }, Effect::Continuous { what: Objects::Target(0), kind: ContinuousEffectKind::GainAbility(Box::new(price)), until_end_of_turn: false }])).with_text("{T}: Put a music counter on target creature. If it doesn't have \"At the beginning of your upkeep, destroy this creature unless you pay {1} for each music counter on it,\" it gains that ability."))
}
