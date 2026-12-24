use crate::helpers::*;
use crate::ids::GOLD_RUSH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gold Rush: Create a Treasure token. Until end of turn, up to one target creature gets +2/+2 for each Treasure you control.
pub fn card() -> CardDefinition {
    let treasures = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Treasure").you_control(),
            )),
            2,
        )
    };
    CardDefinition::instant(GOLD_RUSH, "Gold Rush", "{1}{G}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::create_tokens(token("otj", token_ids::TREASURE), 1),
            Effect::Pump {
                what: Objects::Target(0),
                power: treasures(),
                toughness: treasures(),
            },
        ]),
    )
}
