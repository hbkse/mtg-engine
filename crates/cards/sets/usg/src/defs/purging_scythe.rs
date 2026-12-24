use crate::ids::PURGING_SCYTHE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Purging Scythe: At the beginning of your upkeep, this artifact deals 2 damage to the creature with the least toughness. If two or more creatures are tied for least toughness, you choose one of them.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PURGING_SCYTHE, "Purging Scythe", "{5}")
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![Effect::choose_objects(PlayerRef::Controller, ObjectFilter::creature().max_toughness_amount(Amount::Aggregate { over: Objects::Matching(ObjectFilter::creature()), what: Aggregate::LeastToughness }), 1).named("chosen"), Effect::DealDamage { from: Objects::This, to: DamageTo::Each(ObjectFilter::creature().among(Objects::named("chosen"))), amount: Amount::Fixed(2) }])).with_text("At the beginning of your upkeep, this artifact deals 2 damage to the creature with the least toughness. If two or more creatures are tied for least toughness, you choose one of them."))
}
