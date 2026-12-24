use crate::ids::HIGHSPIRE_INFUSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Highspire Infusion: Target creature gets +3/+3 until end of turn. You get {E}{E} (two energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIGHSPIRE_INFUSION, "Highspire Infusion", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::energy(PlayerRef::Controller, 2),
        ]),
    )
}
