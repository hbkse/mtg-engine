use crate::ids::ORDER_OF_THE_SACRED_TORCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Order of the Sacred Torch: {T}, Pay 1 life: Counter target black spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_THE_SACRED_TORCH,
        "Order of the Sacred Torch",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayLife(1)],
            vec![TargetSpec::object(
                ObjectFilter::spell().color(Color::Black),
            )],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: None,
            },
        )
        .with_text("{T}, Pay 1 life: Counter target black spell."),
    )
}
