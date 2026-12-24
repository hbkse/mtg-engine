use crate::helpers::*;
use crate::ids::ENGULF_THE_SHORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Engulf the Shore: Return to their owners' hands all creatures with toughness less than or equal to the number of Islands you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENGULF_THE_SHORE, "Engulf the Shore", "{3}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::creature().max_toughness_amount(count(
                ObjectFilter::permanent().subtype("Island").you_control(),
            )),
        )),
    )
}
