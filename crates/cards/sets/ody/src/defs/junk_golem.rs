use crate::helpers::*;
use crate::ids::JUNK_GOLEM;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Junk Golem: This creature enters with three +1/+1 counters on it.
// At the beginning of your upkeep, sacrifice this creature unless you remove a +1/+1 counter from it.
// {1}, Discard a card: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUNK_GOLEM, "Junk Golem", "{4}", &["Golem"], 0, 0)
    .also_type(CardType::Artifact)
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(3)))
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], unless_paid(PlayerRef::Controller, ResolutionCost::Perform { effect: Box::new(Effect::RemoveCounters { from: Objects::This, counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(1) }), payable: None }, Effect::sacrifice(Objects::This))).with_text("At the beginning of your upkeep, sacrifice this creature unless you remove a +1/+1 counter from it."))
    .with_ability(Ability::activated(vec![mana("{1}"), Cost::DiscardCard], vec![], plus_one_counter(Objects::This)).with_text("{1}, Discard a card: Put a +1/+1 counter on this creature."))
}
