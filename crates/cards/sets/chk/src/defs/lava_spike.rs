use crate::ids::LAVA_SPIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lava Spike: Lava Spike deals 3 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAVA_SPIKE, "Lava Spike", "{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(3, 0),
        )
}
