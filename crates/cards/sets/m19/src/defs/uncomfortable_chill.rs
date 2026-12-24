use crate::helpers::*;
use crate::ids::UNCOMFORTABLE_CHILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Uncomfortable Chill: Creatures your opponents control get -2/-0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNCOMFORTABLE_CHILL, "Uncomfortable Chill", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            pump_all(opponents_creatures(), Amount::Fixed(-2)),
            Effect::draw(1),
        ]),
    )
}
