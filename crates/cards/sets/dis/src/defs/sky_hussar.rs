use crate::helpers::*;
use crate::ids::SKY_HUSSAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Sky Hussar: Flying
// When this creature enters, untap all creatures you control.
// Forecast — Tap two untapped white and/or blue creatures you control, Reveal this card from your hand: Draw a card. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKY_HUSSAR, "Sky Hussar", "{3}{W}{U}", &["Human", "Knight"], 4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::when_enters(Effect::Untap(Objects::Matching(
            creatures_you_control(),
        ))).with_text("When this creature enters, untap all creatures you control."))
        .with_ability(Ability::forecast(
            vec![Cost::tap_matching(
                creatures_you_control()
                    .color(Color::White)
                    .color(Color::Blue),
                2,
            )],
            vec![],
            Effect::draw(1),
            "Forecast — Tap two untapped white and/or blue creatures you control, Reveal this card from your hand: Draw a card. (Activate only during your upkeep and only once each turn.)",
        ))
}
