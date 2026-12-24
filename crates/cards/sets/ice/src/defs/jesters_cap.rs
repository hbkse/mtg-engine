use crate::helpers::*;
use crate::ids::JESTERS_CAP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jester's Cap: {2}, {T}, Sacrifice this artifact: Search target player's library for three cards and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JESTERS_CAP, "Jester's Cap", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::player()],
            // Rule 701.23d: a search for cards with no stated quality finds
            // as many as it can.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library(),
                min: 3,
                max: 3,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
        .with_text("{2}, {T}, Sacrifice this artifact: Search target player's library for three cards and exile them. Then that player shuffles."),
    )
}
