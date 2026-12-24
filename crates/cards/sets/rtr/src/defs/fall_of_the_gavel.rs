use crate::ids::FALL_OF_THE_GAVEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fall of the Gavel: Counter target spell. You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALL_OF_THE_GAVEL, "Fall of the Gavel", "{3}{W}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::gain_life(5)]),
    )
}
