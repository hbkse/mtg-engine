use crate::helpers::*;
use crate::ids::UTTER_END;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Utter End: Exile target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UTTER_END, "Utter End", "{2}{W}{B}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::exile(Objects::Target(0)),
    )
}
