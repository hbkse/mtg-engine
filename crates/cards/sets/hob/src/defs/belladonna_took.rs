use crate::helpers::*;
use crate::ids::BELLADONNA_TOOK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Belladonna Took: Whenever a token you control enters, you gain 1 life if this is the first time this ability has resolved this turn. If it's the second time, draw a card. If it's the third time, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    let nth = |n| Condition::AmountEquals {
        amount: Amount::ThisAbilityResolutionsThisTurn,
        n,
    };
    CardDefinition::creature(
        BELLADONNA_TOOK,
        "Belladonna Took",
        "{1}{W}",
        &["Halfling", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().token(true)),
            vec![],
            Effect::seq(vec![
                Effect::when(nth(1), Effect::gain_life(1)),
                Effect::when(nth(2), Effect::draw(1)),
                Effect::when(
                    nth(3),
                    plus_one_counter_on(Objects::Matching(creatures_you_control())),
                ),
            ]),
        )
        .with_text("Whenever a token you control enters, you gain 1 life if this is the first time this ability has resolved this turn. If it's the second time, draw a card. If it's the third time, put a +1/+1 counter on each creature you control."),
    )
}
