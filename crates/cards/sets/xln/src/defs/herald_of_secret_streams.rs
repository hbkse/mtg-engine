use crate::helpers::*;
use crate::ids::HERALD_OF_SECRET_STREAMS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::CounterKind;

// Herald of Secret Streams: Creatures you control with +1/+1 counters on them can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_SECRET_STREAMS,
        "Herald of Secret Streams",
        "{3}{U}",
        &["Merfolk", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        restriction: Restriction::CantBeBlocked,
    }))
}
