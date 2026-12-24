use crate::ids::BLESSED_WINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;

// Blessed Wine: You gain 1 life.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLESSED_WINE, "Blessed Wine", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_life(1),
            // Rule 603.7a: a delayed triggered ability.
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    )
}
