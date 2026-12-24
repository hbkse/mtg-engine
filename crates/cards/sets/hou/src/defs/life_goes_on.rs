use crate::ids::LIFE_GOES_ON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Life Goes On: You gain 4 life. If a creature died this turn, you gain 8 life instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIFE_GOES_ON, "Life Goes On", "{G}").spell(
        vec![],
        Effect::if_else(
            Condition::creature_died_this_turn(),
            Effect::gain_life(8),
            Effect::gain_life(4),
        ),
    )
}
