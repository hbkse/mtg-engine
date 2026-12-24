use crate::helpers::*;
use crate::ids::REDROCK_SENTINEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Defender};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Redrock Sentinel: Defender
// {2}, {T}, Sacrifice a land: Draw a card and create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(REDROCK_SENTINEL, "Redrock Sentinel", "{3}", &["Golem"], 2, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                ],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::create_tokens(token("otj", token_ids::TREASURE), 1),
                ]),
            )
            .with_text("{2}, {T}, Sacrifice a land: Draw a card and create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
}
