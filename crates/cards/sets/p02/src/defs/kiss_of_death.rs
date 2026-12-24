use crate::helpers::*;
use crate::ids::KISS_OF_DEATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kiss of Death: Kiss of Death deals 4 damage to target opponent or planeswalker. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KISS_OF_DEATH, "Kiss of Death", "{4}{B}{B}").spell(
        vec![opponent_or_planeswalker()],
        Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(4)]),
    )
}
