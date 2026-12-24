use crate::helpers::*;
use crate::ids::SILVERGLADE_PATHFINDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::{CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Silverglade Pathfinder: {1}{G}, {T}, Discard a card: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVERGLADE_PATHFINDER, "Silverglade Pathfinder", "{1}{G}", &["Dryad", "Spellshaper"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{1}{G}, {T}, Discard a card: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."),
        )
}
