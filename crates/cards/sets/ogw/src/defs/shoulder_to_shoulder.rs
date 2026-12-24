use crate::ids::SHOULDER_TO_SHOULDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shoulder to Shoulder: Support 2. (Put a +1/+1 counter on each of up to two target creatures.)
// Draw a card.
pub fn card() -> CardDefinition {
    // Rule 701.41a: the support targets come first (0 and 1).
    let targets = TargetSpec::support(2, false);
    CardDefinition::sorcery(SHOULDER_TO_SHOULDER, "Shoulder to Shoulder", "{2}{W}").spell(
        targets,
        Effect::seq(vec![Effect::support(2), Effect::draw(1)]),
    )
}
