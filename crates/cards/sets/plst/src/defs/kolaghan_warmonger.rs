use crate::ids::KOLAGHAN_WARMONGER;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Kolaghan Warmonger: Haste
// Whenever this creature attacks, look at the top six cards of your library. You may reveal a Dragon card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOLAGHAN_WARMONGER,
        "Kolaghan Warmonger",
        "{2}{R}",
        &["Ogre", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_attacks(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(6),
            filter: ObjectFilter::card_in_library().subtype("Dragon"),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("Whenever this creature attacks, look at the top six cards of your library. You may reveal a Dragon card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
