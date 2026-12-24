use crate::helpers::*;
use crate::ids::AMANDA_GRAYSON_LOGICS_LINK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Amanda Grayson, Logic's Link: Affinity for Vulcans (This spell costs {1} less to cast for each Vulcan you control.)
// Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMANDA_GRAYSON_LOGICS_LINK, "Amanda Grayson, Logic's Link", "{3}{G}", &["Human", "Advisor"], 2, 3)
    .legendary()
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().subtype("Vulcan").you_control(),
    ))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you control."),
    )
}
