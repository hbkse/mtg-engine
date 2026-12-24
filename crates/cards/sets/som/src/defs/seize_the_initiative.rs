use crate::ids::SEIZE_THE_INITIATIVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Seize the Initiative: Target creature gets +1/+1 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEIZE_THE_INITIATIVE, "Seize the Initiative", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ]),
    )
}
