use crate::helpers::*;
use crate::ids::SIEGEBREAKER_GIANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Siegebreaker Giant: Trample
// {3}{R}: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGEBREAKER_GIANT,
        "Siegebreaker Giant",
        "{3}{R}{R}",
        &["Giant", "Warrior"],
        6,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{3}{R}: Target creature can't block this turn."),
    )
}
