use crate::ids::LEAD_BY_EXAMPLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lead by Example: Support 2. (Put a +1/+1 counter on each of up to two target creatures.)
pub fn card() -> CardDefinition {
    // Rule 701.41a: the support targets come first (0 and 1).
    let targets = TargetSpec::support(2, false);
    CardDefinition::instant(LEAD_BY_EXAMPLE, "Lead by Example", "{1}{G}")
        .spell(targets, Effect::support(2))
}
