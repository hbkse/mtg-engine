use crate::helpers::*;
use crate::ids::IMMACULATE_MAGISTRATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Immaculate Magistrate: {T}: Put a +1/+1 counter on target creature for each Elf you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMMACULATE_MAGISTRATE,
        "Immaculate Magistrate",
        "{3}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                // Counted as it resolves.
                count: count(ObjectFilter::permanent().subtype("Elf").you_control()),
            },
        )
        .with_text("{T}: Put a +1/+1 counter on target creature for each Elf you control."),
    )
}
