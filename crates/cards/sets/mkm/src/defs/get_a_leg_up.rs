use crate::helpers::*;
use crate::ids::GET_A_LEG_UP;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Get a Leg Up: Until end of turn, target creature gets +1/+1 for each creature you control and gains reach.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GET_A_LEG_UP, "Get a Leg Up", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
            Effect::gain_keyword(Objects::Target(0), Reach),
        ]),
    )
}
