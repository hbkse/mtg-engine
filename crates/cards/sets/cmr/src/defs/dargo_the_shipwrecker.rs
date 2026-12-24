use crate::helpers::*;
use crate::ids::DARGO_THE_SHIPWRECKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dargo, the Shipwrecker: As an additional cost to cast this spell, you may sacrifice any number of artifacts and/or creatures. This spell costs {2} less to cast for each permanent sacrificed this way and {2} less to cast for each other artifact or creature you've sacrificed this turn.
// Trample
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARGO_THE_SHIPWRECKER,
        "Dargo, the Shipwrecker",
        "{6}{R}",
        &["Giant", "Pirate"],
        7,
        5,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    // Rules 601.2b / 601.2f: the sacrifices announced reduce the total cost,
    // which is locked in before any of them is made (601.2h).
    .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
        artifact_or_creature().you_control(),
        0,
    )))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::PaidForCost,
            what: Aggregate::Count,
        }),
        2,
    )))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::count_this_turn(
            EventFilter::new(EventKind::Sacrificed).by(Who::You).object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_type(&[CardType::Artifact, CardType::Creature]),
            ),
        )),
        2,
    )))
    .with_keywords(&[Trample])
}
