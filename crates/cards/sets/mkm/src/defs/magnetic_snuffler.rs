use crate::helpers::*;
use crate::ids::MAGNETIC_SNUFFLER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Magnetic Snuffler: When this creature enters, return target Equipment card from your graveyard to the battlefield attached to this creature.
// Whenever you sacrifice an artifact, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGNETIC_SNUFFLER,
        "Magnetic Snuffler",
        "{5}",
        &["Construct"],
        4,
        4,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Equipment"),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: Some(Objects::This),
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this creature enters, return target Equipment card from your graveyard to the battlefield attached to this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(Artifact)),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you sacrifice an artifact, put a +1/+1 counter on this creature."),
    )
}
