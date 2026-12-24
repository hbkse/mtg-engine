use crate::helpers::*;
use crate::ids::HYDROLASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Hydrolash: Attacking creatures get -2/-0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HYDROLASH, "Hydrolash", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            pump_all(ObjectFilter::creature().attacking(), Amount::Fixed(-2)),
            Effect::draw(1),
        ]),
    )
}
