use crate::ids::JAYAS_FIRENADO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Jaya's Firenado: Jaya's Firenado deals 5 damage to target creature or planeswalker. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JAYAS_FIRENADO, "Jaya's Firenado", "{4}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![Effect::damage(5, 0), Effect::scry(1)]),
    )
}
