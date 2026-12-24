use crate::ids::CHOSEN_OF_MARKOV_MARKOVS_SERVANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Chosen of Markov: {T}, Tap an untapped Vampire you control: Transform this creature.
// // Markov's Servant:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHOSEN_OF_MARKOV_MARKOVS_SERVANT,
        "Chosen of Markov",
        "{2}{B}",
        &["Human"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(ObjectFilter::creature().you_control().subtype("Vampire"), 1),
            ],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("{T}, Tap an untapped Vampire you control: Transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            CHOSEN_OF_MARKOV_MARKOVS_SERVANT,
            "Markov's Servant",
            "",
            &["Vampire"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Black]),
    )
}
