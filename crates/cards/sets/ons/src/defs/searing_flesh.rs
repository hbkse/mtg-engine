use crate::helpers::*;
use crate::ids::SEARING_FLESH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Searing Flesh: Searing Flesh deals 7 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEARING_FLESH, "Searing Flesh", "{6}{R}")
        .spell(vec![opponent_or_planeswalker()], Effect::damage(7, 0))
}
