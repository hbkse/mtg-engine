use crate::ids::MOON_GIRL_AND_DEVIL_DINOSAUR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Moon Girl and Devil Dinosaur: Whenever you draw your second card each turn, until end of turn, Moon Girl and Devil Dinosaur's base power and toughness become 6/6 and they gain trample.
// Whenever an artifact you control enters, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOON_GIRL_AND_DEVIL_DINOSAUR,
        "Moon Girl and Devil Dinosaur",
        "{1}{G}{U}",
        &["Human", "Dinosaur", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::seq(vec![
                // Rule 613.4b: sets base power and toughness.
                Effect::set_base_power_toughness(Objects::This, Amount::Fixed(6), Amount::Fixed(6), true),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("Whenever you draw your second card each turn, until end of turn, Moon Girl and Devil Dinosaur's base power and toughness become 6/6 and they gain trample."),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an artifact you control enters, draw a card. This ability triggers only once each turn."),
    )
}
