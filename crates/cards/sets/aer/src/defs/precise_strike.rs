use crate::ids::PRECISE_STRIKE;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Precise Strike: Target creature gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRECISE_STRIKE, "Precise Strike", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), FirstStrike),
        ]),
    )
}
