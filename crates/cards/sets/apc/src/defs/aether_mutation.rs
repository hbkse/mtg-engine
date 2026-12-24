use crate::helpers::*;
use crate::ids::AETHER_MUTATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Aether Mutation: Return target creature to its owner's hand. Create X 1/1 green Saproling creature tokens, where X is that creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AETHER_MUTATION, "Aether Mutation", "{3}{G}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            // Rule 608.2h: its mana value as it last existed.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("apc", token_ids::SAPROLING),
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
