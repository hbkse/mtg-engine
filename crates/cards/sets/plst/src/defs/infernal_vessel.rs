use crate::helpers::*;
use crate::ids::INFERNAL_VESSEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Infernal Vessel: When this creature dies, if it wasn't a Demon, return it to the battlefield under its owner's control with two +1/+1 counters on it. It's a Demon in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFERNAL_VESSEL,
        "Infernal Vessel",
        "{2}{B}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::attached_self()),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                    .subtype("Demon"),
            })),
            vec![],
            Effect::seq(vec![
                // Rule 611.2e: it's a Demon as it enters.
                Effect::EntersWith {
                    what: Objects::Triggering,
                    changes: CharacteristicChanges {
                        add_subtypes: strings(&["Demon"]),
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(2))],
                },
            ]),
        )
        .with_text("When this creature dies, if it wasn't a Demon, return it to the battlefield under its owner's control with two +1/+1 counters on it. It's a Demon in addition to its other types."),
    )
}
