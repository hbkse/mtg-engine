use crate::helpers::*;
use crate::ids::FRONTLINE_RUSH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Frontline Rush: Choose one —
// • Create two 1/1 red Goblin creature tokens.
// • Target creature gets +X/+X until end of turn, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRONTLINE_RUSH, "Frontline Rush", "{R}{W}").modal(vec![
        (
            vec![],
            Effect::create_tokens(token("tdm", token_ids::GOBLIN_1_1_RED), 2),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
        ),
    ])
}
