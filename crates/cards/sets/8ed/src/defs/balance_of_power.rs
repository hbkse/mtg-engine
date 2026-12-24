use crate::helpers::*;
use crate::ids::BALANCE_OF_POWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Balance of Power: If target opponent has more cards in hand than you, draw cards equal to the difference.
pub fn card() -> CardDefinition {
    let difference = || {
        Amount::Minus(
            Box::new(count(ObjectFilter::card_in_hand().controlled_by_target(0))),
            Box::new(count(ObjectFilter::card_in_hand().you_control())),
        )
    };
    CardDefinition::sorcery(BALANCE_OF_POWER, "Balance of Power", "{3}{U}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::when(
            Condition::AmountAtLeast {
                amount: difference(),
                n: 1,
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: difference(),
            },
        ),
    )
}
