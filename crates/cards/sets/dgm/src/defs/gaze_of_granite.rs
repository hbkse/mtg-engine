use crate::helpers::*;
use crate::ids::GAZE_OF_GRANITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Gaze of Granite: Destroy each nonland permanent with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAZE_OF_GRANITE, "Gaze of Granite", "{X}{B}{B}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            nonland_permanent().max_mana_value_amount(Amount::X),
        )),
    )
}
