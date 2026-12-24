use crate::helpers::*;
use crate::ids::AURA_MUTATION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aura Mutation: Destroy target enchantment. Create X 1/1 green Saproling creature tokens, where X is that enchantment's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AURA_MUTATION, "Aura Mutation", "{G}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        // Rule 608.2h: the mana value as it last existed on the battlefield.
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("inv", token_ids::SAPROLING),
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
