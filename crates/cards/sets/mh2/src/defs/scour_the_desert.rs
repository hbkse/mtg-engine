use crate::helpers::*;
use crate::ids::SCOUR_THE_DESERT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Scour the Desert: Exile target creature card from your graveyard. Create X 1/1 white Bird creature tokens with flying, where X is the exiled card's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCOUR_THE_DESERT, "Scour the Desert", "{3}{W}{W}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            // Ruling: its toughness as it was in the graveyard.
            Effect::CallAmount {
                name: "toughness".into(),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            },
            Effect::exile(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("mh2", token_ids::BIRD_1_1_WHITE),
                Amount::named("toughness"),
            ),
        ]),
    )
}
