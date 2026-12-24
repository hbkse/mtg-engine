use crate::helpers::*;
use crate::ids::STOLEN_GRAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stolen Grain: Stolen Grain deals 5 damage to target opponent or planeswalker. You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STOLEN_GRAIN, "Stolen Grain", "{4}{B}{B}").spell(
        vec![opponent_or_planeswalker()],
        Effect::seq(vec![Effect::damage(5, 0), Effect::gain_life(5)]),
    )
}
