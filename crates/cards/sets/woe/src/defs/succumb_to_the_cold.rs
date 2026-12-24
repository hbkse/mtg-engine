use crate::helpers::*;
use crate::ids::SUCCUMB_TO_THE_COLD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Succumb to the Cold: Tap one or two target creatures an opponent controls. Put a stun counter on each of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUCCUMB_TO_THE_COLD, "Succumb to the Cold", "{2}{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().opponent_controls()),
            TargetSpec::object(ObjectFilter::creature().opponent_controls()).optional(),
        ],
        tap_and_stun(Objects::EachTarget),
    )
}
