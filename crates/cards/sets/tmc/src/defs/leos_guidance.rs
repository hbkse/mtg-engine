use crate::helpers::*;
use crate::ids::LEOS_GUIDANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leo's Guidance: Put a +1/+1 counter on each of up to three target creatures. Untap them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEOS_GUIDANCE, "Leo's Guidance", "{2}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            plus_one_counter_on(Objects::EachTarget),
            Effect::Untap(Objects::EachTarget),
        ]),
    )
}
