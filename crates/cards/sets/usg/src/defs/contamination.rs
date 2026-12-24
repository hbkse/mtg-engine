use crate::helpers::*;
use crate::ids::CONTAMINATION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Contamination: At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a creature.
// If a land is tapped for mana, it produces {B} instead of any other type and amount.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONTAMINATION, "Contamination", "{2}{B}")
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Sacrifice { filter: creatures_you_control() }, then: None, otherwise: Some(Box::new(Effect::sacrifice(Objects::This))) }).with_text("At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a creature."))
// Rules 106.12b / 614.1a: one {B}, whatever type and amount the land would produce.
.with_ability(Ability::Static(StaticAbility::Replace { event: ProposedEvent::tapped_for_mana(ObjectFilter::permanent().with_type(CardType::Land)), instead: Instead::ProducesType { options: vec![ManaType::Black], amount: Some(1) } }))
}
