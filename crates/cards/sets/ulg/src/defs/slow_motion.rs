use crate::helpers::*;
use crate::ids::SLOW_MOTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Slow Motion: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, that player sacrifices that creature unless they pay {2}.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SLOW_MOTION, "Slow Motion", "{2}{U}", ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached), vec![], Effect::PayOrElse { payer: PlayerRef::Triggering, cost: ResolutionCost::Mana { mana: cost("{2}"), life: 0 }, then: None, otherwise: Some(Box::new(Effect::sacrifice_by(Objects::Attached, PlayerRef::Triggering))) }).with_text("At the beginning of the upkeep of enchanted creature's controller, that player sacrifices that creature unless they pay {2}."))
.with_ability(aura_returns_to_hand())
}
