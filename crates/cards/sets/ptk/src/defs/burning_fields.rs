use crate::helpers::*;
use crate::ids::BURNING_FIELDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Burning Fields: Burning Fields deals 5 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURNING_FIELDS, "Burning Fields", "{4}{R}")
        .spell(vec![opponent_or_planeswalker()], Effect::damage(5, 0))
}
