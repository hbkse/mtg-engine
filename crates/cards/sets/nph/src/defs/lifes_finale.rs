use crate::ids::LIFES_FINALE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Life's Finale: Destroy all creatures, then search target opponent's library for up to three creature cards and put them into their graveyard. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIFES_FINALE, "Life's Finale", "{4}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            // Rule 701.23b: a search for a stated quality may find fewer.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 3,
                destination: CardDestination::Graveyard,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ]),
    )
}
