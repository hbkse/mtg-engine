use crate::ids::DAZZLING_LIGHTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dazzling Lights: Target creature gets -3/-0 until end of turn.
// Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DAZZLING_LIGHTS, "Dazzling Lights", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -3, 0), Effect::surveil(2)]),
    )
}
