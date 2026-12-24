use crate::helpers::*;
use crate::ids::AVENGER_OF_THE_FALLEN;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Avenger of the Fallen: Deathtouch
// Mobilize X, where X is the number of creature cards in your graveyard. (Whenever this creature attacks, create X tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVENGER_OF_THE_FALLEN,
        "Avenger of the Fallen",
        "{2}{B}",
        &["Human", "Warrior"],
        2,
        4,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::mobilize_x(
        count(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .with_type(CardType::Creature),
        ),
        "the number of creature cards in your graveyard",
    ))
}
