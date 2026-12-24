use crate::helpers::*;
use crate::ids::JEAN_LUC_MON_CAPITAINE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Jean-Luc, Mon Capitaine: Flying
// Federation — Faeries you control enter with an additional +1/+1 counter on them for each creature type among non-Borg creatures you already control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEAN_LUC_MON_CAPITAINE,
        "Jean-Luc, Mon Capitaine",
        "{2}{U}{R}{W}",
        &["Human", "Officer"],
        5,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::permanent().subtype("Faerie").you_control(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            // "Already": not the Faerie entering.
            over: Objects::Matching(
                creatures_you_control()
                    .not_subtype("Borg")
                    .other_than(Objects::Affected),
            ),
            what: Aggregate::DistinctSubtypes(CardType::Creature),
        },
        condition: None,
    }))
}
