use crate::ids::INORDINATE_RAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Inordinate Rage: Target creature gets +3/+2 until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INORDINATE_RAGE, "Inordinate Rage", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 3, 2), Effect::scry(1)]),
    )
}
