use crate::helpers::*;
use crate::ids::ILYSIAN_CARYATID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Ilysian Caryatid: {T}: Add one mana of any color. If you control a creature with power 4 or greater, add two mana of any one color instead.
pub fn card() -> CardDefinition {
    let any_color = |n: u32| {
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: n,
        })
    };
    CardDefinition::creature(
        ILYSIAN_CARYATID,
        "Ilysian Caryatid",
        "{1}{G}",
        &["Plant"],
        1,
        1,
    )
    .with_ability(tap_mana_ability(Effect::if_else(
        ferocious(),
        any_color(2),
        any_color(1),
    )))
}
