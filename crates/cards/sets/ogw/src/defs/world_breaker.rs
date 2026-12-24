use crate::helpers::*;
use crate::ids::WORLD_BREAKER;
use mtg_engine_core::ability::{Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

use mtg_engine_core::ability::Ability;

// World Breaker: Devoid (This card has no color.)
// When you cast this spell, exile target artifact, enchantment, or land.
// Reach
// {2}{C}, Sacrifice a land: Return this card from your graveyard to your hand. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WORLD_BREAKER, "World Breaker", "{6}{G}", &["Eldrazi"], 5, 7)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                    CardType::Artifact,
                    CardType::Enchantment,
                    CardType::Land,
                ]))],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("When you cast this spell, exile target artifact, enchantment, or land."),
        )
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            activated(
                vec![
                    mana("{2}{C}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
                ],
                vec![],
                Effect::ReturnToHand(Objects::This),
                false,
                true,
                None,
            )
            .with_text("{2}{C}, Sacrifice a land: Return this card from your graveyard to your hand. ({C} represents colorless mana.)"),
        )
}
