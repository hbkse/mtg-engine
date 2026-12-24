use crate::ids::GHALTA_STAMPEDE_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Ghalta, Stampede Tyrant: Trample
// When Ghalta enters, put any number of creature cards from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHALTA_STAMPEDE_TYRANT,
        "Ghalta, Stampede Tyrant",
        "{5}{G}{G}{G}",
        &["Elder", "Dinosaur"],
        12,
        12,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Battlefield,
            rest: RestDestination::Stay,
            together: vec![],
        })
        .with_text("When Ghalta enters, put any number of creature cards from your hand onto the battlefield."),
    )
}
