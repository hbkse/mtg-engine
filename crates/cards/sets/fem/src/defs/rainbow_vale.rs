use crate::helpers::*;
use crate::ids::RAINBOW_VALE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayerRef};

// Rainbow Vale: {T}: Add one mana of any color. An opponent gains control of this land at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::land(RAINBOW_VALE, "Rainbow Vale").with_ability(tap_mana_ability(Effect::seq(
        vec![
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
            at_next_end_step(Effect::GainControl {
                what: Objects::This,
                player: PlayerRef::EachOpponent,
                until_end_of_turn: false,
            }),
        ],
    )))
}
