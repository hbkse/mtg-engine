use crate::helpers::*;
use crate::ids::AIM_HIGH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aim High: Untap target creature. It gets +2/+2 and gains reach until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AIM_HIGH, "Aim High", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            pump_and_grant(0, 2, 2, Keyword::Reach),
        ]),
    )
}
