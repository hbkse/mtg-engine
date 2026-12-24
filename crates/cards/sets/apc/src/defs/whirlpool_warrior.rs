use crate::helpers::*;
use crate::ids::WHIRLPOOL_WARRIOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Whirlpool Warrior: When this creature enters, shuffle the cards from your hand into your library, then draw that many cards.
// {R}, Sacrifice this creature: Each player shuffles the cards from their hand into their library, then draws that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIRLPOOL_WARRIOR,
        "Whirlpool Warrior",
        "{2}{U}",
        &["Merfolk", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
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
        ]))
        .with_text("When this creature enters, shuffle the cards from your hand into your library, then draw that many cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![],
            each_player_reshuffles_their_hand(),
        )
        .with_text("{R}, Sacrifice this creature: Each player shuffles the cards from their hand into their library, then draws that many cards."),
    )
}
