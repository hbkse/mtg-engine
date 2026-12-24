use crate::helpers::*;
use crate::ids::BACKSTREET_BRUISER;
use mtg_engine_core::ability::{Keyword::Defender, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Backstreet Bruiser: Defender
// As long as there are two or more counters among creatures you control, this creature can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BACKSTREET_BRUISER,
        "Backstreet Bruiser",
        "{1}{U}",
        &["Octopus", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(self_static(
        // Rule 122.1: counters of any kinds, on one creature or several.
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().you_control()),
                what: Aggregate::TotalCountersOfAllKinds,
            },
            n: 2,
        },
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
