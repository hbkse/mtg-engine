use crate::helpers::*;
use crate::ids::COSMIC_LARVA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;

// Cosmic Larva: Trample
// At the beginning of your upkeep, sacrifice this creature unless you sacrifice two lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COSMIC_LARVA, "Cosmic Larva", "{1}{R}{R}", &["Beast"], 7, 6)
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::SacrificeSeveral { filter: land(), count: 2 }, then: None, otherwise: Some(Box::new(Effect::sacrifice(Objects::This))) }).with_text("At the beginning of your upkeep, sacrifice this creature unless you sacrifice two lands."))
}
