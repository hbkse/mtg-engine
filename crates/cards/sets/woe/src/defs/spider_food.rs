use crate::helpers::*;
use crate::ids::SPIDER_FOOD;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spider Food: Destroy up to one target artifact, enchantment, or creature with flying. Create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPIDER_FOOD, "Spider Food", "{2}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with_type(CardType::Artifact),
                ObjectFilter::permanent().with_type(CardType::Enchantment),
                ObjectFilter::creature().with_keyword(Flying),
            ]))
            .optional(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("woe", token_ids::FOOD), 1),
        ]),
    )
}
