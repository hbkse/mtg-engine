use crate::ids::INFURIATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Infuriate: Target creature gets +3/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFURIATE, "Infuriate", "{R}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, 2))
}
