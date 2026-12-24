use crate::helpers::*;
use crate::ids::MOUSER_ATTACK;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mouser Attack!: Choose one —
// • Create a 1/1 colorless Robot artifact creature token.
// • Target creature gets +3/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOUSER_ATTACK, "Mouser Attack!", "{1}{R}").modal(vec![
        (
            vec![],
            Effect::create_tokens(token("tmt", token_ids::ROBOT_1_1_COLORLESS_ARTIFACT), 1),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 3, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ]),
        ),
    ])
}
