use crate::ids::ABSORB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Absorb: Counter target spell. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABSORB, "Absorb", "{W}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::gain_life(3)]),
    )
}
