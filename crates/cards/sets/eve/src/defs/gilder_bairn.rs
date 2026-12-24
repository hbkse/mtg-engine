use crate::helpers::*;
use crate::ids::GILDER_BAIRN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gilder Bairn: {2}{G/U}, {Q}: Double the number of each kind of counter on target permanent. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILDER_BAIRN,
        "Gilder Bairn",
        "{1}{G/U}{G/U}",
        &["Ouphe"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G/U}"), Cost::Untap],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: None,
            },
        )
        .with_text("{2}{G/U}, {Q}: Double the number of each kind of counter on target permanent."),
    )
}
