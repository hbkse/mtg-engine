use crate::helpers::*;
use crate::ids::CLEARWATER_GOBLET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Clearwater Goblet: Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast it.)
// At the beginning of your upkeep, you may gain life equal to the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLEARWATER_GOBLET, "Clearwater Goblet", "{5}")
.sunburst()
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::Optional { effect: Box::new(Effect::GainLife { player: PlayerRef::Controller, amount: charge_counters() }) }).with_text("At the beginning of your upkeep, you may gain life equal to the number of charge counters on this artifact."))
}
