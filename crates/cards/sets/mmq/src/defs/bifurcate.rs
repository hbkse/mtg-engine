use crate::helpers::*;
use crate::ids::BIFURCATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bifurcate: Search your library for a permanent card with the same name as target nontoken creature, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BIFURCATE, "Bifurcate", "{3}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().token(false))],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .any_type(&CardType::PERMANENT_TYPES)
                .same_name_as_target(0),
            1,
            CardDestination::Battlefield,
        ),
    )
}
