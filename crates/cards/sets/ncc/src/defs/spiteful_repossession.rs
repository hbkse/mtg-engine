use crate::helpers::*;
use crate::ids::SPITEFUL_REPOSSESSION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Spiteful Repossession: Spiteful Repossession deals damage to each opponent who controls more lands than you equal to the difference. Then create a number of Treasure tokens equal to the damage dealt this way.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::sorcery(SPITEFUL_REPOSSESSION, "Spiteful Repossession", "{4}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                // Rule 120.8: no more lands than you, no damage.
                amount: Amount::at_least_zero(Amount::Minus(
                    Box::new(count(lands().opponent_controls())),
                    Box::new(count(lands().you_control())),
                )),
            }
            .named("damaged"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ncc", token_ids::TREASURE),
                Amount::named("damaged"),
            ),
        ]),
    )
}
