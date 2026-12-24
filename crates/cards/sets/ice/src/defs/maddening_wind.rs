use crate::ids::MADDENING_WIND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Maddening Wind: Enchant creature
// Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of the upkeep of enchanted creature's controller, this Aura deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MADDENING_WIND,"Maddening Wind","{2}{G}",ObjectFilter::creature())
.with_ability(Ability::cumulative_upkeep("{G}"))
.with_ability(Ability::triggered(Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached), vec![], Effect::damage(2, DamageTo::Players(PlayerRef::Triggering))).with_text("At the beginning of the upkeep of enchanted creature's controller, this Aura deals 2 damage to that player."))
}
