use crate::helpers::*;
use crate::ids::ACADEMY_RECTOR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Academy Rector: When this creature dies, you may exile it. If you do, search your library for an enchantment card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ACADEMY_RECTOR, "Academy Rector", "{3}{W}", &["Human", "Cleric"], 1, 2)
.with_ability(may_exile_as_it_dies(Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Enchantment), 1, CardDestination::Battlefield), "When this creature dies, you may exile it. If you do, search your library for an enchantment card, put that card onto the battlefield, then shuffle."))
}
