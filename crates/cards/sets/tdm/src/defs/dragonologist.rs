use crate::ids::DRAGONOLOGIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Dragonologist: When this creature enters, look at the top six cards of your library. You may reveal an instant, sorcery, or Dragon card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Untapped Dragons you control have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONOLOGIST,
        "Dragonologist",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(6),
            filter: ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::card_in_library().any_type(&[CardType::Instant, CardType::Sorcery]),
                ObjectFilter::card_in_library().subtype("Dragon"),
            ]),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top six cards of your library. You may reveal an instant, sorcery, or Dragon card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Dragon")
            .you_control()
            .tapped(false),
        Keyword::Hexproof,
    ))
}
