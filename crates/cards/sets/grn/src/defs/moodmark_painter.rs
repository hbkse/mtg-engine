use crate::helpers::*;
use crate::ids::MOODMARK_PAINTER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Moodmark Painter: Undergrowth — When this creature enters, target creature gains menace and gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOODMARK_PAINTER,
        "Moodmark Painter",
        "{2}{B}{B}",
        &["Human", "Shaman"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Menace),
                // X is determined as the ability resolves.
                Effect::Pump {
                    what: Objects::Target(0),
                    power: undergrowth(),
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("Undergrowth — When this creature enters, target creature gains menace and gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard."),
    )
}
