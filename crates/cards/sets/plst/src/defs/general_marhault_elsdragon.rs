use crate::helpers::*;
use crate::ids::GENERAL_MARHAULT_ELSDRAGON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// General Marhault Elsdragon: Whenever a creature you control becomes blocked, it gets +3/+3 until end of turn for each creature blocking it.
pub fn card() -> CardDefinition {
    let blockers = || {
        count(
            ObjectFilter::creature()
                .blocking(ObjectFilter::in_zone(FilterZone::Any).among(Objects::Triggering)),
        )
    };
    CardDefinition::creature(
        GENERAL_MARHAULT_ELSDRAGON,
        "General Marhault Elsdragon",
        "{2}{R}{G}",
        &["Elf", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: creatures_you_control(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: Amount::Scaled(Box::new(blockers()), 3),
                toughness: Amount::Scaled(Box::new(blockers()), 3),
            },
        )
        .with_text("Whenever a creature you control becomes blocked, it gets +3/+3 until end of turn for each creature blocking it."),
    )
}
