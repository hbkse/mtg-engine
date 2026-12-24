use crate::ids::MIGHT_OF_OAKS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Might of Oaks: Target creature gets +7/+7 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIGHT_OF_OAKS, "Might of Oaks", "{3}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 7, 7))
}
