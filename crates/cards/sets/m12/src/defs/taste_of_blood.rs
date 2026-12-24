use crate::ids::TASTE_OF_BLOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Taste of Blood: Taste of Blood deals 1 damage to target player or planeswalker and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TASTE_OF_BLOOD, "Taste of Blood", "{B}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![Effect::damage(1, 0), Effect::gain_life(1)]),
    )
}
