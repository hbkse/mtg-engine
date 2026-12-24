use crate::ids::MAD_DOG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Mad Dog: At the beginning of your end step, if this creature didn't attack or come under your control this turn, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAD_DOG, "Mad Dog", "{1}{R}", &["Dog"], 2, 2)
    .with_ability(Ability::triggered_if(Trigger::your_end_step(), Condition::Matches { what: Objects::This, filter: ObjectFilter::attached_self().controlled_since_turn_began(true).with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))) }, vec![], Effect::sacrifice(Objects::This)).with_text("At the beginning of your end step, if this creature didn't attack or come under your control this turn, sacrifice it."))
}
