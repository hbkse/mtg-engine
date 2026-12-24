use crate::ids::AERIAL_MANEUVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aerial Maneuver: Target creature gets +1/+1 and gains flying and first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AERIAL_MANEUVER, "Aerial Maneuver", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ]),
    )
}
