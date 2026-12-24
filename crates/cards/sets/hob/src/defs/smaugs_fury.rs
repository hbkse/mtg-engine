use crate::ids::SMAUGS_FURY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Smaug's Fury: Target creature gets +3/+0 and gains reach and first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMAUGS_FURY, "Smaug's Fury", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ]),
    )
}
