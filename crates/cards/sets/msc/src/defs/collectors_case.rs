use crate::helpers::*;
use crate::ids::COLLECTORS_CASE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Collector's Case: When this artifact enters, tap up to one target creature and put two stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// {3}{U}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COLLECTORS_CASE, "Collector's Case", "{1}{U}")
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature().optional()], tap_and_stun_counters(Objects::Target(0), Amount::Fixed(2))).with_text("When this artifact enters, tap up to one target creature and put two stun counters on it."))
.with_ability(Ability::activated(vec![mana("{3}{U}"), Cost::Tap], vec![TargetSpec::creature()], Effect::Tap(Objects::Target(0))).with_text("{3}{U}, {T}: Tap target creature."))
}
