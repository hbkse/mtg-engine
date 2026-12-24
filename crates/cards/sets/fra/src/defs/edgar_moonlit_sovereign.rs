use crate::helpers::*;
use crate::ids::EDGAR_MOONLIT_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Edgar, Moonlit Sovereign: Flash
// At the beginning of your end step, if you didn't cast a spell this turn, put two +1/+1 counters on Edgar.
// {4}{G}: Put a +1/+1 counter on each creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EDGAR_MOONLIT_SOVEREIGN,
        "Edgar, Moonlit Sovereign",
        "{3}{G}{G}",
        &["Werewolf", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::spells_cast_this_turn(ObjectFilter::spell()),
                n: 1,
            })),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("At the beginning of your end step, if you didn't cast a spell this turn, put two +1/+1 counters on Edgar."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}")],
            vec![],
            plus_one(
                Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
                1,
            ),
        )
        .with_text("{4}{G}: Put a +1/+1 counter on each creature you control with a +1/+1 counter on it."),
    )
}
