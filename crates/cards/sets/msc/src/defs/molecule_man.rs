use crate::helpers::*;
use crate::ids::MOLECULE_MAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Molecule Man: Nonland cards in your hand have miracle {0}. (You may cast a card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLECULE_MAN,
        "Molecule Man",
        "{6}",
        &["Human", "Villain"],
        5,
        5,
    )
    .legendary()
    // Rule 702.94a: the granted miracle applies to a card as it's drawn.
    .with_ability(have(
        ObjectFilter::card_in_hand()
            .you_own()
            .not_type(CardType::Land),
        Ability::miracle("{0}"),
    ))
}
