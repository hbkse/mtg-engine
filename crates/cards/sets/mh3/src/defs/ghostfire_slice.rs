use crate::helpers::*;
use crate::ids::GHOSTFIRE_SLICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghostfire Slice: Devoid (This card has no color.)
// This spell costs {2} less to cast if an opponent controls a multicolored permanent.
// Ghostfire Slice deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GHOSTFIRE_SLICE, "Ghostfire Slice", "{2}{R}")
        .devoid()
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(one_exists(
                    ObjectFilter::permanent()
                        .multicolored()
                        .controlled_by_that_player(),
                )),
            }),
        })
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
