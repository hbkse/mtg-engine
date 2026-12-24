use crate::helpers::*;
use crate::ids::FRACTAL_ANOMALY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Fractal Anomaly: Create a 0/0 green and blue Fractal creature token and put X +1/+1 counters on it, where X is the number of cards you've drawn this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRACTAL_ANOMALY, "Fractal Anomaly", "{U}").spell(
        vec![],
        fractal_with_counters(Amount::cards_drawn_this_turn()),
    )
}
