use crate::ids::HERALD_OF_WAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Herald of War: Flying
// Whenever this creature attacks, put a +1/+1 counter on it.
// Angel spells and Human spells you cast cost {1} less to cast for each +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_WAR,
        "Herald of War",
        "{3}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever this creature attacks, put a +1/+1 counter on it."),
    )
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: ObjectFilter::spell().you_control().any_of(vec![
            ObjectFilter::spell().subtype("Angel"),
            ObjectFilter::spell().subtype("Human"),
        ]),
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
        },
    }))
}
