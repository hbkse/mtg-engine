use crate::ids::PRISMATIC_VISTA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Prismatic Vista: {T}, Pay 1 life, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(PRISMATIC_VISTA, "Prismatic Vista").with_ability(
    Ability::activated(
        vec![Cost::Tap, Cost::PayLife(1), Cost::SacrificeThis],
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Land).supertype(Supertype::Basic),
            1,
            CardDestination::Battlefield,
        ),
    )
    .with_text("{T}, Pay 1 life, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield, then shuffle."),
)
}
