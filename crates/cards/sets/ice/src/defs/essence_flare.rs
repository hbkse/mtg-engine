use crate::helpers::*;
use crate::ids::ESSENCE_FLARE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Essence Flare: Enchant creature
// Enchanted creature gets +2/+0.
// At the beginning of the upkeep of enchanted creature's controller, put a -0/-1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ESSENCE_FLARE,"Essence Flare","{U}",ObjectFilter::creature())
.with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
.with_ability(Ability::triggered(Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached), vec![], put_counters(Objects::Triggering, CounterKind::power_toughness(0, -1), 1)).with_text("At the beginning of the upkeep of enchanted creature's controller, put a -0/-1 counter on that creature."))
}
