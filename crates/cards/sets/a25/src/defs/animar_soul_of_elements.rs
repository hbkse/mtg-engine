use crate::helpers::*;
use crate::ids::ANIMAR_SOUL_OF_ELEMENTS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Animar, Soul of Elements: Protection from white and from black
// Whenever you cast a creature spell, put a +1/+1 counter on Animar.
// Creature spells you cast cost {1} less to cast for each +1/+1 counter on Animar.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANIMAR_SOUL_OF_ELEMENTS,
        "Animar, Soul of Elements",
        "{G}{U}{R}",
        &["Elemental"],
        1,
        1,
    )
    .legendary()
    .with_ability(protection_from(Color::White))
    .with_ability(protection_from(Color::Black))
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a creature spell, put a +1/+1 counter on Animar."),
    )
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: ObjectFilter::spell()
            .you_control()
            .with_type(CardType::Creature),
        amount: counters_on_this(CounterKind::PlusOnePlusOne),
    }))
}
