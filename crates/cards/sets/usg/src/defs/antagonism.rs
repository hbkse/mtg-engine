use crate::ids::ANTAGONISM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::turn::Step;

// Antagonism: At the beginning of each player's end step, this enchantment deals 2 damage to that player unless one of their opponents was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANTAGONISM, "Antagonism", "{3}{R}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::End, Who::Any), vec![], Effect::when(Condition::Not(Box::new(Condition::Happened { event: EventFilter::new(EventKind::DamageDealt).with(EventPredicate::PlayerIs(PlayerRef::EachOtherThanTriggering)), window: Window::ThisTurn })), Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Fixed(2) })).with_text("At the beginning of each player's end step, this enchantment deals 2 damage to that player unless one of their opponents was dealt damage this turn."))
}
