use crate::ids::WHIRLPOOL_RIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Whirlpool Rider: When this creature enters, shuffle the cards from your hand into your library, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHIRLPOOL_RIDER, "Whirlpool Rider", "{1}{U}", &["Merfolk"], 1, 1).with_ability(
        Ability::when_enters(Effect::seq(vec![
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
            position: LibraryPosition::Shuffled,
        }.named("put away"),
        // "That many": the cards shuffled in.
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::named("put away"),
        },
    ]))
            .with_text("When this creature enters, shuffle the cards from your hand into your library, then draw that many cards."),
    )
}
