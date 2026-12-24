use crate::ids::STAUNCH_CREWMATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Staunch Crewmate: When this creature enters, look at the top four cards of your library. You may reveal an artifact or Pirate card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAUNCH_CREWMATE,
        "Staunch Crewmate",
        "{1}{U}",
        &["Human", "Pirate"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::card_in_library().with_type(CardType::Artifact),
                ObjectFilter::card_in_library().subtype("Pirate"),
            ]),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top four cards of your library. You may reveal an artifact or Pirate card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
