use crate::helpers::*;
use crate::ids::CELESTIAL_ANCIENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Celestial Ancient: Flying
// Whenever you cast an enchantment spell, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_ANCIENT,
        "Celestial Ancient",
        "{3}{W}{W}",
        &["Elemental"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Enchantment)),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control()),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you cast an enchantment spell, put a +1/+1 counter on each creature you control."),
    )
}
