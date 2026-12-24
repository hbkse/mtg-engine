use crate::helpers::*;
use crate::ids::ENLARGE;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Enlarge: Target creature gets +7/+7 and gains trample until end of turn. It must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENLARGE, "Enlarge", "{3}{G}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            pump_and_grant(0, 7, 7, Trample),
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
        ]),
    )
}
