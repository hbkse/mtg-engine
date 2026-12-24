use crate::helpers::*;
use crate::ids::LIGHTFOOT_TECHNIQUE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lightfoot Technique: Put a +1/+1 counter on target creature. It gains flying and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTFOOT_TECHNIQUE, "Lightfoot Technique", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one(Objects::Target(0), 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        ]),
    )
}
