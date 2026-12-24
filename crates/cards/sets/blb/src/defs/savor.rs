use crate::helpers::*;
use crate::ids::SAVOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Savor: Target creature gets -2/-2 until end of turn. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAVOR, "Savor", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -2, -2), create_food()]),
    )
}
