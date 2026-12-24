use crate::helpers::*;
use crate::ids::MIGHT_WEAVER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Might Weaver: {2}: Target red or white creature gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIGHT_WEAVER,
        "Might Weaver",
        "{1}{G}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Red)
                    .color(Color::White),
            )],
            Effect::gain_keyword(Objects::Target(0), Trample),
        )
        .with_text("{2}: Target red or white creature gains trample until end of turn."),
    )
}
