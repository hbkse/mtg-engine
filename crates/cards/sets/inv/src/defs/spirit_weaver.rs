use crate::helpers::*;
use crate::ids::SPIRIT_WEAVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spirit Weaver: {2}: Target green or blue creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_WEAVER,
        "Spirit Weaver",
        "{1}{W}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Green)
                    .color(Color::Blue),
            )],
            Effect::pump(0, 0, 1),
        )
        .with_text("{2}: Target green or blue creature gets +0/+1 until end of turn."),
    )
}
