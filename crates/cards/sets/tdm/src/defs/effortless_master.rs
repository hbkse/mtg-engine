use crate::ids::EFFORTLESS_MASTER;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Effortless Master: Vigilance
// Menace (This creature can't be blocked except by two or more creatures.)
// This creature enters with two +1/+1 counters on it if you've cast two or more spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EFFORTLESS_MASTER,
        "Effortless Master",
        "{2}{U}{R}",
        &["Orc", "Monk"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    .with_ability(mtg_engine_core::ability::Ability::Static(
        StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            // The Master itself is one of the spells cast this turn (601.2i)
            // when it was cast.
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::spells_cast_this_turn(ObjectFilter::spell()),
                n: 2,
            }),
        },
    ))
}
