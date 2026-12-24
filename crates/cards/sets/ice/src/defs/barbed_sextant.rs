use crate::helpers::*;
use crate::ids::BARBED_SEXTANT;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::state::DelayedAt;

// Barbed Sextant: {1}, {T}, Sacrifice this artifact: Add one mana of any color. Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BARBED_SEXTANT, "Barbed Sextant", "{1}").with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
            // Rule 603.7a: a delayed triggered ability, created by a mana
            // ability.
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    ))
}
