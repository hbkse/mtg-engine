use crate::helpers::*;
use crate::ids::PARAGON_OF_NEW_DAWNS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Paragon of New Dawns: Other white creatures you control get +1/+1.
// {W}, {T}: Another target white creature you control gains vigilance until end of turn. (Attacking doesn't cause it to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARAGON_OF_NEW_DAWNS,
        "Paragon of New Dawns",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::White).other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                creatures_you_control().color(Color::White).other(),
            )],
            Effect::gain_keyword(Objects::Target(0), Vigilance),
        )
        .with_text(
            "{W}, {T}: Another target white creature you control gains vigilance until end of turn.",
        ),
    )
}
