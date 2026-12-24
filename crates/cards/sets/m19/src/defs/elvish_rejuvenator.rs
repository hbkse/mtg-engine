use crate::ids::ELVISH_REJUVENATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Elvish Rejuvenator: When this creature enters, look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_REJUVENATOR,
        "Elvish Rejuvenator",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(5),
            filter: ObjectFilter::card_in_library().with_type(Land),
            min: 0,
            max: 1,
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order."),
    )
}
