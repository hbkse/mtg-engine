use crate::ids::EXPLOSIVE_VEGETATION;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Explosive Vegetation: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLOSIVE_VEGETATION, "Explosive Vegetation", "{3}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic),
            2,
            CardDestination::BattlefieldTapped,
        ),
    )
}
