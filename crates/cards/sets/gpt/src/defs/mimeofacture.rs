use crate::ids::MIMEOFACTURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mimeofacture: Replicate {3}{U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Choose target permanent an opponent controls. Search that player's library for a card with the same name and put it onto the battlefield under your control. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIMEOFACTURE, "Mimeofacture", "{3}{U}")
        .with_ability(Ability::replicate("{3}{U}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().opponent_controls(),
            )],
            // Rule 701.23b: a search for a named card may find nothing; you
            // choose and control what enters.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::ControllerOfTarget(0)),
                filter: ObjectFilter::card_in_library().same_name_as_target(0),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
}
