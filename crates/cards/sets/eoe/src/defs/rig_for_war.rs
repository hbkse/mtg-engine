use crate::ids::RIG_FOR_WAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rig for War: Target creature gets +3/+0 and gains reach and first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIG_FOR_WAR, "Rig for War", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ]),
    )
}
