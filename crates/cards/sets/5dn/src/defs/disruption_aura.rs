use crate::helpers::*;
use crate::ids::DISRUPTION_AURA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Disruption Aura: Enchant artifact
// Enchanted artifact has "At the beginning of your upkeep, sacrifice this artifact unless you pay its mana cost."
pub fn card() -> CardDefinition {
    CardDefinition::aura(DISRUPTION_AURA, "Disruption Aura", "{2}{U}", ObjectFilter::permanent().with_type(CardType::Artifact))
.with_ability(have(ObjectFilter::attached(), Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::ManaCostOf { of: Objects::This, reduced_by: 0 }, then: None, otherwise: Some(Box::new(Effect::sacrifice(Objects::This))) }).with_text("At the beginning of your upkeep, sacrifice this artifact unless you pay its mana cost.")))
}
