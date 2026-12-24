use crate::helpers::*;
use crate::ids::VADMIR_NEW_BLOOD;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Lifelink, Menace},
    StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vadmir, New Blood: Whenever you commit a crime, put a +1/+1 counter on Vadmir. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
// As long as Vadmir has four or more +1/+1 counters on it, it has menace and lifelink.
pub fn card() -> CardDefinition {
    let four_counters = || Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
        },
        n: 4,
    };
    CardDefinition::creature(
        VADMIR_NEW_BLOOD,
        "Vadmir, New Blood",
        "{1}{B}",
        &["Vampire", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you commit a crime, put a +1/+1 counter on Vadmir. This ability triggers only once each turn."),
    )
    .with_ability(self_static(
        four_counters(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Menace)),
        },
    ))
    .with_ability(self_static(
        four_counters(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        },
    ))
}
