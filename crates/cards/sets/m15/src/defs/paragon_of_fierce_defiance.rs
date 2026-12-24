use crate::helpers::*;
use crate::ids::PARAGON_OF_FIERCE_DEFIANCE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Paragon of Fierce Defiance: Other red creatures you control get +1/+1.
// {R}, {T}: Another target red creature you control gains haste until end of turn. (It can attack and {T} this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARAGON_OF_FIERCE_DEFIANCE,
        "Paragon of Fierce Defiance",
        "{3}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Red).other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::object(
                creatures_you_control().color(Color::Red).other(),
            )],
            Effect::gain_keyword(Objects::Target(0), Haste),
        )
        .with_text(
            "{R}, {T}: Another target red creature you control gains haste until end of turn.",
        ),
    )
}
