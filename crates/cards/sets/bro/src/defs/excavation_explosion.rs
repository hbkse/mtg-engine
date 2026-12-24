use crate::helpers::*;
use crate::ids::EXCAVATION_EXPLOSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Excavation Explosion: Excavation Explosion deals 3 damage to any target. Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXCAVATION_EXPLOSION, "Excavation Explosion", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), create_powerstones(1)]),
    )
}
