use crate::helpers::*;
use crate::ids::DUSKANA_THE_RAGE_MOTHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Duskana, the Rage Mother: When Duskana enters, draw a card for each creature you control with base power and toughness 2/2.
// Whenever a creature you control with base power and toughness 2/2 attacks, it gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKANA_THE_RAGE_MOTHER,
        "Duskana, the Rage Mother",
        "{2}{R}{G}{W}",
        &["Bear"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(two_twos()),
        })
        .with_text("When Duskana enters, draw a card for each creature you control with base power and toughness 2/2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(two_twos()),
            vec![],
            Effect::pump(Objects::Triggering, 3, 3),
        )
        .with_text("Whenever a creature you control with base power and toughness 2/2 attacks, it gets +3/+3 until end of turn."),
    )
}

/// "Creature you control with base power and toughness 2/2" (rule 208.4b).
fn two_twos() -> ObjectFilter {
    let is_two = |filter: ObjectFilter, what: Quantity| {
        let amount = Amount::Quantity {
            of: Objects::Affected,
            what,
        };
        filter
            .amount_for_it_at_least(amount.clone(), 2)
            .with(Predicate::Not(Box::new(Predicate::AmountForItAtLeast {
                amount: Box::new(amount),
                min: 3,
            })))
    };
    let base_power = is_two(creatures_you_control(), Quantity::BasePower);
    is_two(base_power, Quantity::BaseToughness)
}
