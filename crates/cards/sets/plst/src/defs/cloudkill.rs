use crate::ids::CLOUDKILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate};

// Cloudkill: All creatures get -X/-X until end of turn, where X is the greatest mana value of a commander you own on the battlefield or in the command zone.
pub fn card() -> CardDefinition {
    // The greatest mana value of a commander you own, whoever controls it.
    let x = || {
        Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::commander_in_play_or_command_zone(
                    ControllerFilter::You,
                )),
                what: Aggregate::GreatestManaValue,
            }),
            -1,
        )
    };
    CardDefinition::sorcery(CLOUDKILL, "Cloudkill", "{4}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: x(),
            toughness: x(),
        },
    )
}
