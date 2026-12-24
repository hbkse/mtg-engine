use crate::helpers::*;
use crate::ids::ACCESS_DENIED;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Access Denied: Counter target spell. Create X 1/1 colorless Thopter artifact creature tokens with flying, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACCESS_DENIED, "Access Denied", "{3}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 608.2h: its mana value as it last existed.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("nec", token_ids::THOPTER_1_1_COLORLESS),
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
