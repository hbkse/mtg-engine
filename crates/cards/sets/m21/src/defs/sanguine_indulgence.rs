use crate::helpers::*;
use crate::ids::SANGUINE_INDULGENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sanguine Indulgence: This spell costs {3} less to cast if you've gained 3 or more life this turn. Return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SANGUINE_INDULGENCE, "Sanguine Indulgence", "{3}{B}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 3,
            }),
        })
        .spell(
            vec![
                TargetSpec::object(creature_card_in_your_graveyard()).optional(),
                TargetSpec::object(creature_card_in_your_graveyard()).optional(),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::ReturnToHand(Objects::Target(1)),
            ]),
        )
}
