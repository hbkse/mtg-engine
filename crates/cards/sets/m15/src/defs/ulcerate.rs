use crate::helpers::*;
use crate::ids::ULCERATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ulcerate: Target creature gets -3/-3 until end of turn. You lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ULCERATE, "Ulcerate", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -3, -3),
            lose(3, PlayerRef::Controller),
        ]),
    )
}
