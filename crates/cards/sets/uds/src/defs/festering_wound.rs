use crate::helpers::*;
use crate::ids::FESTERING_WOUND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Festering Wound: Enchant creature
// At the beginning of your upkeep, you may put an infection counter on this Aura.
// At the beginning of the upkeep of enchanted creature's controller, this Aura deals X damage to that player, where X is the number of infection counters on this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FESTERING_WOUND, "Festering Wound", "{1}{B}", ObjectFilter::creature())
.with_ability(may_add_counter_each_upkeep("infection", "At the beginning of your upkeep, you may put an infection counter on this Aura."))
.with_ability(Ability::triggered(Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: counters_on_this(named("infection")) }).with_text("At the beginning of the upkeep of enchanted creature's controller, this Aura deals X damage to that player, where X is the number of infection counters on this Aura."))
}
