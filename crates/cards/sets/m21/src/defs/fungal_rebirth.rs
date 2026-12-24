use crate::helpers::*;
use crate::ids::FUNGAL_REBIRTH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Fungal Rebirth: Return target permanent card from your graveyard to your hand. If a creature died this turn, create two 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FUNGAL_REBIRTH, "Fungal Rebirth", "{2}{G}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).you_own(),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::when(
                Condition::creature_died_this_turn(),
                Effect::create_tokens(token("m21", token_ids::SAPROLING), 2),
            ),
        ]),
    )
}
