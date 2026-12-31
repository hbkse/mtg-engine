use crate::helpers::*;
use crate::ids::DOCTOR_OCTOPUS_MASTER_PLANNER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Doctor Octopus, Master Planner: Other Villains you control get +2/+2.
// Your maximum hand size is eight.
// At the beginning of your end step, if you have fewer than eight cards in hand, draw cards equal to the difference.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::creature(
        DOCTOR_OCTOPUS_MASTER_PLANNER,
        "Doctor Octopus, Master Planner",
        "{5}{U}{B}",
        &["Human", "Scientist", "Villain"],
        4,
        8,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().you_control().subtype("Villain").other(),
        2,
        2,
    ))
    .with_ability(Ability::Static(StaticAbility::MaximumHandSize(mtg_engine_core::effect::Amount::Fixed(8))))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: hand(),
                n: 8,
            })),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Minus(Box::new(Amount::Fixed(8)), Box::new(hand())),
            },
        )
        .with_text("At the beginning of your end step, if you have fewer than eight cards in hand, draw cards equal to the difference."),
    )
}
