use crate::helpers::*;
use crate::ids::GLOOMDRIFTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Gloomdrifter: Flying
// Threshold — As long as there are seven or more cards in your graveyard, this creature has "When this creature enters, nonblack creatures get -2/-2 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOOMDRIFTER,
        "Gloomdrifter",
        "{3}{B}",
        &["Zombie", "Minion"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(threshold_has(
        Ability::when_enters(Effect::pump(
            Objects::Matching(ObjectFilter::creature().not_color(Color::Black)),
            -2,
            -2,
        ))
        .with_text("When this creature enters, nonblack creatures get -2/-2 until end of turn."),
    ))
}
