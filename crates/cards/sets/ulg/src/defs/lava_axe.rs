use crate::ids::LAVA_AXE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lava Axe: Lava Axe deals 5 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAVA_AXE, "Lava Axe", "{4}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::damage(5, 0),
    )
}
