use crate::ids::DARING_LEAP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Daring Leap: Target creature gets +1/+1 and gains flying and first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARING_LEAP, "Daring Leap", "{1}{W}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ]),
    )
}
