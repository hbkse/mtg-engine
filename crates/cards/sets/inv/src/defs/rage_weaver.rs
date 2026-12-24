use crate::helpers::*;
use crate::ids::RAGE_WEAVER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rage Weaver: {2}: Target black or green creature gains haste until end of turn. (It can attack and {T} this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGE_WEAVER,
        "Rage Weaver",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Black)
                    .color(Color::Green),
            )],
            Effect::gain_keyword(Objects::Target(0), Haste),
        )
        .with_text("{2}: Target black or green creature gains haste until end of turn."),
    )
}
