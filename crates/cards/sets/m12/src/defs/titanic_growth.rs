use crate::ids::TITANIC_GROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Titanic Growth: Target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TITANIC_GROWTH, "Titanic Growth", "{1}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
}
