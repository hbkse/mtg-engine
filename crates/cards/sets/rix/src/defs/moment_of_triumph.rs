use crate::ids::MOMENT_OF_TRIUMPH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Moment of Triumph: Target creature gets +2/+2 until end of turn. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOMENT_OF_TRIUMPH, "Moment of Triumph", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 2, 2), Effect::gain_life(2)]),
    )
}
