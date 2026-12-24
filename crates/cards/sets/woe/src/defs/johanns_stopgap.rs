use crate::helpers::*;
use crate::ids::JOHANNS_STOPGAP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Johann's Stopgap: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// This spell costs {2} less to cast if it's bargained.
// Return target nonland permanent to its owner's hand. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOHANNS_STOPGAP, "Johann's Stopgap", "{3}{U}")
        .with_ability(Ability::bargain())
        // Rules 601.2b / 601.2f: bargaining is declared before the total
        // cost is determined.
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::bargained()),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
