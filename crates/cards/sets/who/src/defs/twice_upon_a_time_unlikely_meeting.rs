use crate::helpers::control_at_least;
use crate::ids::TWICE_UPON_A_TIME_UNLIKELY_MEETING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Twice Upon a Time: Cast this spell only if you control two or more Doctors.
// Take an extra turn after this one. Exile Twice Upon a Time.
// // Unlikely Meeting: Search your library for a Doctor card, reveal it, put it into your hand, then shuffle. (Then exile this card. You may cast the sorcery later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        TWICE_UPON_A_TIME_UNLIKELY_MEETING,
        "Twice Upon a Time",
        "{4}{U}{U}",
    )
    .with_ability(Ability::CastOnly(control_at_least(
        ObjectFilter::permanent().subtype("Doctor"),
        2,
    )))
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
            Effect::exile(Objects::This),
        ]),
    )
    .with_adventure(
        CardDefinition::sorcery(
            TWICE_UPON_A_TIME_UNLIKELY_MEETING,
            "Unlikely Meeting",
            "{2}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Doctor"),
                1,
                CardDestination::Hand,
            ),
        ),
    )
}
