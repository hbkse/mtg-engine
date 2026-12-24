use crate::helpers::*;
use crate::ids::ARTIFACT_MUTATION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Artifact Mutation: Destroy target artifact. It can't be regenerated. Create X 1/1 green Saproling creature tokens, where X is that artifact's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTIFACT_MUTATION, "Artifact Mutation", "{R}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        // Rule 608.2h: the mana value as it last existed on the battlefield.
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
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
