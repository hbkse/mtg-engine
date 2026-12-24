use crate::ids::UNITY_OF_PURPOSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Unity of Purpose: Support 2. (Put a +1/+1 counter on each of up to two target creatures.)
// Untap each creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    // Rule 701.41a: the support targets come first (0 and 1).
    let targets = TargetSpec::support(2, false);
    CardDefinition::instant(UNITY_OF_PURPOSE, "Unity of Purpose", "{3}{U}").spell(
        targets,
        Effect::seq(vec![
            Effect::support(2),
            Effect::Untap(Objects::Matching(
                ObjectFilter::creature()
                    .you_control()
                    .with_counter(CounterKind::PlusOnePlusOne),
            )),
        ]),
    )
}
