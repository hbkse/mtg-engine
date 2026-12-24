use crate::helpers::*;
use crate::ids::LIFESPINNER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Lifespinner: {T}, Sacrifice three Spirits: Search your library for a legendary Spirit permanent card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIFESPINNER, "Lifespinner", "{3}{G}", &["Spirit"], 3, 3)
.with_ability(Ability::activated(vec![Cost::Tap, Cost::sacrifice_permanents(ObjectFilter::permanent().subtype("Spirit").you_control(), 3, vec![])], vec![], Effect::search_library(permanent_card(FilterZone::Library).subtype("Spirit").supertype(Supertype::Legendary), 1, CardDestination::Battlefield)).with_text("{T}, Sacrifice three Spirits: Search your library for a legendary Spirit permanent card, put it onto the battlefield, then shuffle."))
}
