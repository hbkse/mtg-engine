use crate::ids::MANGARA_OF_CORONDOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mangara of Corondor: {T}: Exile Mangara and target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANGARA_OF_CORONDOR,
        "Mangara of Corondor",
        "{1}{W}{W}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::exile(Objects::Target(0)),
            ]),
        )
        .with_text("{T}: Exile Mangara and target permanent."),
    )
}
