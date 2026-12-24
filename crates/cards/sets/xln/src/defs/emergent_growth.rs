use crate::ids::EMERGENT_GROWTH;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Emergent Growth: Target creature gets +5/+5 until end of turn and must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMERGENT_GROWTH, "Emergent Growth", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 5, 5),
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
        ]),
    )
}
