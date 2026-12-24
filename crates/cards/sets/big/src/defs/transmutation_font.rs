use crate::helpers::*;
use crate::ids::TRANSMUTATION_FONT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Together};

// Transmutation Font: {T}: Create your choice of a Blood token, a Clue token, or a Food token.
// {3}, {T}, Sacrifice three artifact tokens with different names: Search your library for an artifact card, put it onto the battlefield, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let make = |id| Effect::create_tokens(token("big", id), 1);
    CardDefinition::artifact(TRANSMUTATION_FONT, "Transmutation Font", "{5}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ChoiceOf(vec![
                    make(token_ids::BLOOD),
                    make(token_ids::CLUE),
                    make(token_ids::FOOD),
                ]),
            )
            .with_text("{T}: Create your choice of a Blood token, a Clue token, or a Food token."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    // Rule 201.2c: no two of them share a name.
                    Cost::sacrifice_permanents(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .token(true),
                        3,
                        vec![Together::DifferentNames],
                    ),
                ],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{3}, {T}, Sacrifice three artifact tokens with different names: Search your library for an artifact card, put it onto the battlefield, then shuffle. Activate only as a sorcery."),
        )
}
