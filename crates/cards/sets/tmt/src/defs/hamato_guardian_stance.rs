use crate::helpers::*;
use crate::ids::HAMATO_GUARDIAN_STANCE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Hamato Guardian Stance: Target creature gets +1/+3 and gains flying until end of turn. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAMATO_GUARDIAN_STANCE, "Hamato Guardian Stance", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![pump_and_grant(0, 1, 3, Flying), Effect::scry(1)]),
    )
}
