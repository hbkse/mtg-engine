use crate::helpers::*;
use crate::ids::VAMPIRIC_TOUCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vampiric Touch: Vampiric Touch deals 2 damage to target opponent or planeswalker and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VAMPIRIC_TOUCH, "Vampiric Touch", "{2}{B}").spell(
        vec![opponent_or_planeswalker()],
        Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
    )
}
