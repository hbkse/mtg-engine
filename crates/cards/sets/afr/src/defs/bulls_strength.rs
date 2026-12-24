use crate::helpers::*;
use crate::ids::BULLS_STRENGTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bull's Strength: Target creature gets +2/+2 and gains trample until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BULLS_STRENGTH, "Bull's Strength", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            pump_and_grant(0, 2, 2, Keyword::Trample),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
