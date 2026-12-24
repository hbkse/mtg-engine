use crate::helpers::*;
use crate::ids::STEW_THE_CONEYS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Quantity};
use mtg_engine_core::target::TargetSpec;

// Stew the Coneys: Target creature you control deals damage equal to its power to target creature you don't control. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(STEW_THE_CONEYS, "Stew the Coneys", "{2}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            deals_its(0, 1, Quantity::Power),
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        ]),
    )
}
