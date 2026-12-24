use crate::helpers::*;
use crate::ids::DELIVER_FROM_CHAOS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Deliver from Chaos: Exile target artifact or creature. Create X 1/1 colorless Borg artifact creature tokens, where X is that permanent's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DELIVER_FROM_CHAOS, "Deliver from Chaos", "{3}{W}{B}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            // Rule 608.2h: its mana value as it last exists on the battlefield.
            Effect::SetX(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            }),
            Effect::exile(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("trc", token_ids::BORG),
                Amount::X,
            ),
        ]),
    )
}
