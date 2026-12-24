use crate::ids::SPHINX_OF_THE_CHIMES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, SharedQuality, Together};

// Sphinx of the Chimes: Flying
// Discard two nonland cards with the same name: Draw four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_THE_CHIMES,
        "Sphinx of the Chimes",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::discard_cards(
                ObjectFilter::card_in_hand().not_type(CardType::Land),
                2,
                vec![Together::Share(SharedQuality::Name)],
            )],
            vec![],
            Effect::draw(4),
        )
        .with_text("Discard two nonland cards with the same name: Draw four cards."),
    )
}
