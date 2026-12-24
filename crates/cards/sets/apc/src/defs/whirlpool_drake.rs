use crate::ids::WHIRLPOOL_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Whirlpool Drake: Flying
// When this creature enters, shuffle the cards from your hand into your library, then draw that many cards.
// When this creature dies, shuffle the cards from your hand into your library, then draw that many cards.
pub fn card() -> CardDefinition {
    let cycle = || {
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                position: LibraryPosition::Shuffled,
            }
            .named("put away"),
            // "That many": the cards shuffled in.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("put away"),
            },
        ])
    };
    CardDefinition::creature(WHIRLPOOL_DRAKE, "Whirlpool Drake", "{3}{U}", &["Drake"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::when_enters(cycle()).with_text("When this creature enters, shuffle the cards from your hand into your library, then draw that many cards."))
        .with_ability(Ability::when_dies(cycle()).with_text("When this creature dies, shuffle the cards from your hand into your library, then draw that many cards."))
}
