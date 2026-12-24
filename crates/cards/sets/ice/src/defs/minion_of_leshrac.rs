use crate::helpers::*;
use crate::ids::MINION_OF_LESHRAC;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Minion of Leshrac: Protection from black
// At the beginning of your upkeep, this creature deals 5 damage to you unless you sacrifice a creature other than this creature. If this creature deals damage to you this way, tap it.
// {T}: Destroy target creature or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINION_OF_LESHRAC,"Minion of Leshrac","{4}{B}{B}{B}",&["Demon","Minion"],5,5)
.with_ability(Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Black)))
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Sacrifice { filter: creatures_you_control().other() }, then: None, otherwise: Some(Box::new(Effect::seq(vec![Effect::damage(5, DamageTo::Players(PlayerRef::Controller)).named("damaged"), Effect::when(Condition::AmountAtLeast { amount: Amount::named("damaged"), n: 1 }, Effect::Tap(Objects::This))]))) }).with_text("At the beginning of your upkeep, this creature deals 5 damage to you unless you sacrifice a creature other than this creature. If this creature deals damage to you this way, tap it."))
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]))], Effect::Destroy(Objects::Target(0))).with_text("{T}: Destroy target creature or land."))
}
