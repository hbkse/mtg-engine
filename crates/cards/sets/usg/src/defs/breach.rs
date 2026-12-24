use crate::ids::BREACH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Breach: Target creature gets +2/+0 and gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREACH, "Breach", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(Objects::Target(0), 2, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Fear),
        ]),
    )
}
