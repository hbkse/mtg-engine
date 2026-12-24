use crate::ids::VALOR_MADE_REAL;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Valor Made Real: Target creature can block any number of creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VALOR_MADE_REAL, "Valor Made Real", "{W}").spell(
        vec![TargetSpec::creature()],
        // Rule 509.1a.
        Effect::restrict(Objects::Target(0), Restriction::BlockAnyNumber),
    )
}
