use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::helpers::*;
use crate::ids::ASTROLABE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Astrolabe: {1}, {T}, Sacrifice this artifact: Add two mana of any one color. Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ASTROLABE, "Astrolabe", "{3}").with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
        then_draw_next_upkeep(Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 2,
        })),
    ))
}
