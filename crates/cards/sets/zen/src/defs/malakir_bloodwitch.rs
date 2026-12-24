use crate::helpers::*;
use crate::ids::MALAKIR_BLOODWITCH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Malakir Bloodwitch: Flying, protection from white
// When this creature enters, each opponent loses life equal to the number of Vampires you control. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALAKIR_BLOODWITCH,
        "Malakir Bloodwitch",
        "{3}{B}{B}",
        &["Vampire", "Shaman"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: count(ObjectFilter::permanent().subtype("Vampire").you_control()),
            }.named("life"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("life"),
            },
        ]))
        .with_text("When this creature enters, each opponent loses life equal to the number of Vampires you control. You gain life equal to the life lost this way."),
    )
}
