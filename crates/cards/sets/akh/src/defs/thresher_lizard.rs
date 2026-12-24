use crate::helpers::*;
use crate::ids::THRESHER_LIZARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thresher Lizard: This creature gets +1/+2 as long as you have one or fewer cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRESHER_LIZARD,
        "Thresher Lizard",
        "{2}{R}",
        &["Lizard"],
        3,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().you_own()),
            n: 2,
        })),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(2),
        },
    ))
}
