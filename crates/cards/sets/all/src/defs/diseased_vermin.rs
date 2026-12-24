use crate::helpers::*;
use crate::ids::DISEASED_VERMIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Diseased Vermin: Whenever this creature deals combat damage to a player, put an infection counter on it.
// At the beginning of your upkeep, this creature deals X damage to target opponent previously dealt damage by it, where X is the number of infection counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DISEASED_VERMIN,"Diseased Vermin","{2}{B}",&["Rat"],1,1)
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], put_counters(Objects::This, named("infection"), 1)).with_text("Whenever this creature deals combat damage to a player, put an infection counter on it."))
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::with_filter(TargetFilter::PlayerWhere { who: ControllerFilter::Opponent, condition: Box::new(Condition::Happened { event: EventFilter::new(EventKind::DamageDealt).source(ObjectFilter::attached_self()).with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)), window: Window::ThisGame }), only_as_chosen: false })], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("infection")) } }).with_text("At the beginning of your upkeep, this creature deals X damage to target opponent previously dealt damage by it, where X is the number of infection counters on it."))
}
