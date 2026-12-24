use crate::ids::ARCHELOS_LAGOON_MYSTIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Archelos, Lagoon Mystic: As long as Archelos is tapped, other permanents enter tapped.
// As long as Archelos is untapped, other permanents enter untapped.
pub fn card() -> CardDefinition {
    let is_tapped = |tapped| Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().tapped(tapped),
    };
    CardDefinition::creature(
        ARCHELOS_LAGOON_MYSTIC,
        "Archelos, Lagoon Mystic",
        "{1}{B}{G}{U}",
        &["Turtle", "Shaman"],
        2,
        4,
    )
    .legendary()
    // Rule 614.1c.
    .with_ability(Ability::as_long_as(
        is_tapped(true),
        StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent().other(),
        },
    ))
    .with_ability(Ability::as_long_as(
        is_tapped(false),
        StaticAbility::EntersUntapped {
            filter: ObjectFilter::permanent().other(),
        },
    ))
}
