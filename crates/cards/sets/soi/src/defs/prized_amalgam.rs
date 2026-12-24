use crate::ids::PRIZED_AMALGAM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Prized Amalgam: Whenever a creature enters, if it entered from your graveyard or you cast it from your graveyard, return this card from your graveyard to the battlefield tapped at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Rule 603.6a: it entered from your graveyard (a card there is its
    // owner's), or it was a spell you cast from your graveyard (601.2a,
    // 400.7d: who cast it, whoever controls it now).
    let from_your_graveyard = EventFilter::enters(ObjectFilter::creature().you_own())
        .with(EventPredicate::From(FilterZone::Graveyard));
    let cast_from_your_graveyard = EventFilter::enters(
        ObjectFilter::creature()
            .you_own()
            .cast_from(FilterZone::Graveyard)
            .cast_by(ControllerFilter::You),
    );
    CardDefinition::creature(PRIZED_AMALGAM, "Prized Amalgam", "{1}{U}{B}", &["Zombie"], 3, 3)
        .with_ability(
            // It functions only from your graveyard; "this card" is the
            // card there, and a delayed trigger finds no other (400.7).
            Ability::triggered_from_graveyard(
                Trigger::AnyOf(vec![
                    Trigger::On(from_your_graveyard),
                    Trigger::On(cast_from_your_graveyard),
                ]),
                None,
                vec![],
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                ),
            )
            .with_text("Whenever a creature enters, if it entered from your graveyard or you cast it from your graveyard, return this card from your graveyard to the battlefield tapped at the beginning of the next end step."),
        )
}
