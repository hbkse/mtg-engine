use crate::helpers::*;
use crate::ids::SUN_DROPLET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::turn::Step;

// Sun Droplet: Whenever you're dealt damage, put that many charge counters on this artifact.
// At the beginning of each upkeep, you may remove a charge counter from this artifact. If you do, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUN_DROPLET, "Sun Droplet", "{2}")
.with_ability(Ability::triggered(Trigger::player_dealt_damage(Who::You, None), vec![], Effect::PutCounters { on: Objects::This, counter: named("charge"), count: Amount::EventAmount }).with_text("Whenever you're dealt damage, put that many charge counters on this artifact."))
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::Optional { effect: Box::new(Effect::seq(vec![remove_charge_counter(), Effect::gain_life(1)])) }).with_text("At the beginning of each upkeep, you may remove a charge counter from this artifact. If you do, you gain 1 life."))
}
