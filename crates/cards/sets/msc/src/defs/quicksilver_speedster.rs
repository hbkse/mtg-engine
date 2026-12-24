use crate::ids::QUICKSILVER_SPEEDSTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Quicksilver, Speedster: Flash
// Double strike, haste
// As long as Quicksilver is tapped, you may cast spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSILVER_SPEEDSTER,
        "Quicksilver, Speedster",
        "{3}{U}{R}",
        &["Mutant", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::DoubleStrike, Keyword::Haste])
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(true),
        },
        StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell(),
        },
    ))
}
