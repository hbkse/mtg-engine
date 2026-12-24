use crate::ids::ICE_OUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Ice Out: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// This spell costs {1} less to cast if it's bargained.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ICE_OUT, "Ice Out", "{1}{U}{U}")
        .with_ability(Ability::bargain())
        // Rules 601.2b / 601.2f: bargaining is declared before the total
        // cost is determined.
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::bargained()),
        })
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
