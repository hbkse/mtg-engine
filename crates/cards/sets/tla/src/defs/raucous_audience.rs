use crate::helpers::*;
use crate::ids::RAUCOUS_AUDIENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Green;

// Raucous Audience: {T}: Add {G}. If you control a creature with power 4 or greater, add {G}{G} instead.
pub fn card() -> CardDefinition {
    let add_green = |n: u32| {
        Effect::produce(ManaProduce::Choice {
            options: vec![Green],
            count: n,
        })
    };
    CardDefinition::creature(
        RAUCOUS_AUDIENCE,
        "Raucous Audience",
        "{1}{G}",
        &["Human", "Citizen"],
        2,
        1,
    )
    .with_ability(tap_mana_ability(Effect::if_else(
        ferocious(),
        add_green(2),
        add_green(1),
    )))
}
