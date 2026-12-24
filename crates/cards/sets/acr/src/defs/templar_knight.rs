use crate::helpers::*;
use crate::ids::TEMPLAR_KNIGHT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Templar Knight: Vigilance
// {W}, Tap five untapped attacking creatures you control named Templar Knight: Search your library for a legendary artifact card, put it onto the battlefield, then shuffle.
// A deck can have any number of cards named Templar Knight.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPLAR_KNIGHT,
        "Templar Knight",
        "{1}{W}",
        &["Human", "Knight"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![
                mana("{W}"),
                Cost::tap_matching(
                    creatures_you_control().attacking().named("Templar Knight"),
                    5,
                ),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .supertype(Supertype::Legendary)
                    .with_type(CardType::Artifact),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{W}, Tap five untapped attacking creatures you control named Templar Knight: Search your library for a legendary artifact card, put it onto the battlefield, then shuffle."),
    )
}
