use crate::helpers::*;
use crate::ids::PERENNATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Perennation: Return target permanent card from your graveyard to the battlefield with a hexproof counter and an indestructible counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PERENNATION, "Perennation", "{3}{W}{B}{G}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).you_control(),
        )],
        // Rule 122.6a: it enters with both kinds of counters.
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            tapped: false,
            counters: vec![
                (CounterKind::Named("hexproof".into()), Amount::Fixed(1)),
                (
                    CounterKind::Named("indestructible".into()),
                    Amount::Fixed(1),
                ),
            ],
            under: None,
            attached_to: None,
        },
    )
}
