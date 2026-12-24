use crate::helpers::*;
use crate::ids::TENACIOUS_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Tenacious Hunter: As long as a creature has a -1/-1 counter on it, this creature has vigilance and deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENACIOUS_HUNTER,
        "Tenacious Hunter",
        "{2}{G}{G}",
        &["Crocodile"],
        4,
        4,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne)),
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne)),
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
        },
    ))
}
