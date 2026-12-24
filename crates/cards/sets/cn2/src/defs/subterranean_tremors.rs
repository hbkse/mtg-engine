use crate::helpers::*;
use crate::ids::SUBTERRANEAN_TREMORS;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Subterranean Tremors: Subterranean Tremors deals X damage to each creature without flying. If X is 4 or more, destroy all artifacts. If X is 8 or more, create an 8/8 red Lizard creature token.
pub fn card() -> CardDefinition {
    let x_at_least = |n| Condition::AmountAtLeast {
        amount: Amount::X,
        n,
    };
    CardDefinition::sorcery(SUBTERRANEAN_TREMORS, "Subterranean Tremors", "{X}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::X,
            },
            Effect::when(
                x_at_least(4),
                Effect::Destroy(Objects::Matching(artifact())),
            ),
            Effect::when(
                x_at_least(8),
                Effect::create_tokens(token("cn2", token_ids::LIZARD_8_8_RED), 1),
            ),
        ]),
    )
}
