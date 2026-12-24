use crate::ids::BRIGHT_REPRISAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bright Reprisal: Destroy target attacking creature. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRIGHT_REPRISAL, "Bright Reprisal", "{4}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
    )
}
