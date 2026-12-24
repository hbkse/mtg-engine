use crate::helpers::*;
use crate::ids::CLOAK_AND_PHASER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cloak and Phaser: Strange new worlds — This spell costs {X} less to cast, where X is the number of differently named lands you control.
// Create two 2/2 black Romulan creature tokens. Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLOAK_AND_PHASER, "Cloak and Phaser", "{8}{U}")
        .with_ability(Ability::CostsLessBy(Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            what: Aggregate::DistinctNames,
        }))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("trk", token_ids::ROMULAN), 2),
                Effect::draw(2),
                discard(1),
            ]),
        )
}
