use crate::helpers::*;
use crate::ids::PARAGON_OF_GATHERING_MISTS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Paragon of Gathering Mists: Other blue creatures you control get +1/+1.
// {U}, {T}: Another target blue creature you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    let other_blue = || {
        ObjectFilter::creature()
            .color(Color::Blue)
            .you_control()
            .other()
    };
    CardDefinition::creature(
        PARAGON_OF_GATHERING_MISTS,
        "Paragon of Gathering Mists",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::anthem(other_blue(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::object(other_blue())],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text(
            "{U}, {T}: Another target blue creature you control gains flying until end of turn.",
        ),
    )
}
