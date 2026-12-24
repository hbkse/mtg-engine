use crate::helpers::*;
use crate::ids::VESSEL_OF_VOLATILITY;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Vessel of Volatility: {1}{R}, Sacrifice this enchantment: Add {R}{R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VESSEL_OF_VOLATILITY, "Vessel of Volatility", "{1}{R}")
        .with_ability(mana_ability(
            vec![mana("{1}{R}"), Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red; 4])),
        ))
}
