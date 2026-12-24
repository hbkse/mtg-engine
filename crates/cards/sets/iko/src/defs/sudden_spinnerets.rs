use crate::helpers::*;
use crate::ids::SUDDEN_SPINNERETS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sudden Spinnerets: Target creature gets +1/+3 until end of turn. Put a reach counter on it. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_SPINNERETS, "Sudden Spinnerets", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 3),
            put_counters(Objects::Target(0), named("reach"), 1),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
