use crate::ids::ENLIGHTENED_CONFIDANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Enlightened Confidant: Lifelink
// At the beginning of your end step, if you gained life this turn, surveil 1. If you put a card with mana value less than or equal to the amount of life you gained this turn into your graveyard this way, put that card into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENLIGHTENED_CONFIDANT,
        "Enlightened Confidant",
        "{1}{W}",
        &["Kor", "Cleric"],
        2,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 1,
            },
            vec![],
            Effect::seq(vec![
                Effect::surveil(1).named("surveiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("surveiled"),
                        filter: ObjectFilter::card_in_graveyard()
                            .max_mana_value_amount(Amount::life_gained_this_turn()),
                    },
                    Effect::ReturnToHand(Objects::named("surveiled")),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, if you gained life this turn, surveil 1. If you put a card with mana value less than or equal to the amount of life you gained this turn into your graveyard this way, put that card into your hand."),
    )
}
