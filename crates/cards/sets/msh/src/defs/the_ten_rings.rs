use crate::helpers::*;
use crate::ids::THE_TEN_RINGS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Ten Rings: Your maximum hand size is ten.
// At the beginning of your end step, if you have fewer than ten cards in hand, draw cards equal to the difference.
pub fn card() -> CardDefinition {
    let in_hand = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::artifact(THE_TEN_RINGS, "The Ten Rings", "{8}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::MaximumHandSize(mtg_engine_core::effect::Amount::Fixed(10))))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: in_hand(),
                    n: 10,
                })),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Minus(Box::new(Amount::Fixed(10)), Box::new(in_hand())),
                },
            )
            .with_text("At the beginning of your end step, if you have fewer than ten cards in hand, draw cards equal to the difference."),
        )
}
