use crate::helpers::*;
use crate::ids::FALLAJI_EXCAVATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fallaji Excavation: Create three tapped Powerstone tokens. You gain 3 life. (The tokens are artifacts with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FALLAJI_EXCAVATION, "Fallaji Excavation", "{3}{G}{G}").spell(
        vec![],
        Effect::seq(vec![create_powerstones(3), Effect::gain_life(3)]),
    )
}
