use crate::helpers::*;
use crate::ids::DEATH_MUTATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Death Mutation: Destroy target nonblack creature. It can't be regenerated. Create X 1/1 green Saproling creature tokens, where X is that creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_MUTATION, "Death Mutation", "{6}{B}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Black),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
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
