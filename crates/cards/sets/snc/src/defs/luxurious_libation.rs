use crate::helpers::*;
use crate::ids::LUXURIOUS_LIBATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Luxurious Libation: Target creature gets +X/+X until end of turn. Create a 1/1 green and white Citizen creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LUXURIOUS_LIBATION, "Luxurious Libation", "{X}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::X,
            },
            Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1),
        ]),
    )
}
