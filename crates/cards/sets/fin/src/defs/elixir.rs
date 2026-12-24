use crate::helpers::*;
use crate::ids::ELIXIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Elixir: This artifact enters tapped.
// {5}, {T}, Exile this artifact: Shuffle all nonland cards from your graveyard into your library. You gain life equal to the number of cards shuffled into your library this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELIXIR, "Elixir", "{1}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .not_type(CardType::Land),
                        ),
                        position: LibraryPosition::Shuffled,
                    }.named("put away"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::named("put away"),
                    },
                ]),
            )
            .with_text("{5}, {T}, Exile this artifact: Shuffle all nonland cards from your graveyard into your library. You gain life equal to the number of cards shuffled into your library this way."),
        )
}
