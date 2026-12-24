use crate::helpers::*;
use crate::ids::POWER_TAINT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Power Taint: Enchant enchantment
// At the beginning of the upkeep of enchanted enchantment's controller, that player loses 2 life unless they pay {2}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(POWER_TAINT, "Power Taint", "{1}{U}", ObjectFilter::permanent().with_type(CardType::Enchantment))
.with_ability(Ability::triggered(Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached), vec![], Effect::PayOrElse { payer: PlayerRef::Triggering, cost: ResolutionCost::Mana { mana: cost("{2}"), life: 0 }, then: None, otherwise: Some(Box::new(lose(2, PlayerRef::Triggering))) }).with_text("At the beginning of the upkeep of enchanted enchantment's controller, that player loses 2 life unless they pay {2}."))
.with_ability(Ability::cycling("{2}"))
}
