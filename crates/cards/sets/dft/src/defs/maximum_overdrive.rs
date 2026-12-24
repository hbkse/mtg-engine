use crate::helpers::*;
use crate::ids::MAXIMUM_OVERDRIVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Maximum Overdrive: Put a +1/+1 counter on target creature. It gains deathtouch and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAXIMUM_OVERDRIVE, "Maximum Overdrive", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        ]),
    )
}
