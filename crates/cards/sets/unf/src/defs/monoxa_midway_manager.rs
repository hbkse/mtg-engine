use crate::helpers::*;
use crate::ids::MONOXA_MIDWAY_MANAGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventPredicate;

// Monoxa, Midway Manager: Whenever you roll a 3 or higher, Monoxa gains first strike until end of turn. If the roll was 4 or higher, it gains menace until end of turn. If the roll was 5 or higher, it gains lifelink until end of turn.
// {6}: Roll a six-sided die.
pub fn card() -> CardDefinition {
    let if_at_least = |n: i32, keyword: Keyword| {
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::EventAmount,
                n,
            },
            Effect::gain_keyword(Objects::This, keyword),
        )
    };
    CardDefinition::creature(MONOXA_MIDWAY_MANAGER, "Monoxa, Midway Manager", "{2}{B}{R}", &["Vampire", "Employee"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::rolls_a_die(Who::You, vec![EventPredicate::AmountAtLeast(3)]),
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                    if_at_least(4, Keyword::Menace),
                    if_at_least(5, Keyword::Lifelink),
                ]),
            )
            .with_text("Whenever you roll a 3 or higher, Monoxa gains first strike until end of turn. If the roll was 4 or higher, it gains menace until end of turn. If the roll was 5 or higher, it gains lifelink until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{6}")], vec![], Effect::roll_die(6, vec![]))
                .with_text("{6}: Roll a six-sided die."),
        )
}
