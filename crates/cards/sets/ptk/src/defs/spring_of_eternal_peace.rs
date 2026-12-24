use crate::ids::SPRING_OF_ETERNAL_PEACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spring of Eternal Peace: You gain 8 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SPRING_OF_ETERNAL_PEACE,
        "Spring of Eternal Peace",
        "{3}{G}{G}",
    )
    .spell(vec![], Effect::gain_life(8))
}
