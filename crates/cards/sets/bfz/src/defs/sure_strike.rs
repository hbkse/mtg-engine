use crate::ids::SURE_STRIKE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sure Strike: Target creature gets +3/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURE_STRIKE, "Sure Strike", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 0),
            Effect::gain_keyword(Objects::Target(0), FirstStrike),
        ]),
    )
}
