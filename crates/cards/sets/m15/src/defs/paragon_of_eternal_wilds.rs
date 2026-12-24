use crate::helpers::*;
use crate::ids::PARAGON_OF_ETERNAL_WILDS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Paragon of Eternal Wilds: Other green creatures you control get +1/+1.
// {G}, {T}: Another target green creature you control gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    let other_green = || creatures_you_control().color(Color::Green).other();
    CardDefinition::creature(
        PARAGON_OF_ETERNAL_WILDS,
        "Paragon of Eternal Wilds",
        "{3}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::anthem(other_green(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::object(other_green())],
            Effect::gain_keyword(Objects::Target(0), Trample),
        )
        .with_text(
            "{G}, {T}: Another target green creature you control gains trample until end of turn.",
        ),
    )
}
