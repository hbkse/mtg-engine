use crate::helpers::*;
use crate::ids::KARUMONIX_THE_RAT_KING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Karumonix, the Rat King: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// Other Rats you control have toxic 1.
// When Karumonix enters, look at the top five cards of your library. You may reveal any number of Rat cards from among them and put the revealed cards into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARUMONIX_THE_RAT_KING,
        "Karumonix, the Rat King",
        "{1}{B}{B}",
        &["Phyrexian", "Rat"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::toxic(1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().you_control().subtype("Rat").other(),
        ability: Box::new(Ability::toxic(1)),
    }))
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(5),
            filter: ObjectFilter::card_in_library().subtype("Rat"),
            min: 0,
            max: 5,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When Karumonix enters, look at the top five cards of your library. You may reveal any number of Rat cards from among them and put the revealed cards into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
