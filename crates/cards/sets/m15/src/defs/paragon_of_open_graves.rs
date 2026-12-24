use crate::helpers::*;
use crate::ids::PARAGON_OF_OPEN_GRAVES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Paragon of Open Graves: Other black creatures you control get +1/+1.
// {2}{B}, {T}: Another target black creature you control gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARAGON_OF_OPEN_GRAVES,
        "Paragon of Open Graves",
        "{3}{B}",
        &["Skeleton", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .color(Color::Black)
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Black)
                    .you_control()
                    .other(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        )
        .with_text("{2}{B}, {T}: Another target black creature you control gains deathtouch until end of turn."),
    )
}
