use crate::helpers::*;
use crate::ids::RAMOSIAN_SKY_MARSHAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Ramosian Sky Marshal: Flying
// {7}, {T}: Search your library for a Rebel permanent card with mana value 6 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMOSIAN_SKY_MARSHAL, "Ramosian Sky Marshal", "{3}{W}{W}", &["Human", "Rebel"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::activated(
            vec![mana("{7}"), Cost::Tap],
            vec![],
            Effect::search_library(permanent_card(FilterZone::Library).subtype("Rebel").max_mana_value(6), 1, CardDestination::Battlefield),
        )
        .with_text("{7}, {T}: Search your library for a Rebel permanent card with mana value 6 or less, put it onto the battlefield, then shuffle."))
}
