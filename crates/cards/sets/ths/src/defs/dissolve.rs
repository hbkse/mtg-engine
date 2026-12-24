use crate::ids::DISSOLVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dissolve: Counter target spell. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISSOLVE, "Dissolve", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::scry(1)]),
    )
}
