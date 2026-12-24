use crate::helpers::ice_age::snow_land;
use crate::helpers::*;
use crate::ids::COLD_SNAP;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Cold Snap: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of each player's upkeep, this enchantment deals damage to that player equal to the number of snow lands they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COLD_SNAP,"Cold Snap","{2}{W}")
.with_ability(Ability::cumulative_upkeep("{2}"))
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: count(snow_land().controlled_by(ControllerFilter::TriggeringPlayer)) }).with_text("At the beginning of each player's upkeep, this enchantment deals damage to that player equal to the number of snow lands they control."))
}
