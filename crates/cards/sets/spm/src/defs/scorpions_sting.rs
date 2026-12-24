use crate::ids::SCORPIONS_STING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scorpion's Sting: Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCORPIONS_STING, "Scorpion's Sting", "{1}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -3))
}
