use crate::helpers::*;
use crate::ids::SILKWING_SCOUT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Silkwing Scout: Flying
// {G}, Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILKWING_SCOUT,
        "Silkwing Scout",
        "{2}{U}",
        &["Faerie", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
                1,
                CardDestination::BattlefieldTapped,
            ),
        )
        .with_text("{G}, Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."),
    )
}
