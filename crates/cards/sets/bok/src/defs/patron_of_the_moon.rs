use crate::helpers::*;
use crate::ids::PATRON_OF_THE_MOON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Patron of the Moon: Moonfolk offering
// Flying
// {1}: Put up to two land cards from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRON_OF_THE_MOON,
        "Patron of the Moon",
        "{5}{U}{U}",
        &["Spirit"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::offering(
        ObjectFilter::permanent().subtype("Moonfolk"),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 2,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{1}: Put up to two land cards from your hand onto the battlefield tapped."),
    )
}
