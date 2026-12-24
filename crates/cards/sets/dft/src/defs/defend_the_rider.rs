use crate::helpers::*;
use crate::ids::DEFEND_THE_RIDER;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Defend the Rider: Choose one —
// • Target permanent you control gains hexproof and indestructible until end of turn.
// • Create a 1/1 colorless Pilot creature token with "This token saddles Mounts and crews Vehicles as though its power were 2 greater."
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFEND_THE_RIDER, "Defend the Rider", "{G}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        ),
        (
            vec![],
            Effect::create_tokens(
                token(
                    "dft",
                    token_ids::PILOT_1_1_COLORLESS_THIS_TOKEN_SADDLES_MOUNTS,
                ),
                1,
            ),
        ),
    ])
}
