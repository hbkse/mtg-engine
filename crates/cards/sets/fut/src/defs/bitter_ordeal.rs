use crate::ids::BITTER_ORDEAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bitter Ordeal: Search target player's library for a card and exile it. Then that player shuffles.
// Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BITTER_ORDEAL, "Bitter Ordeal", "{2}{B}")
        .spell(
            vec![TargetSpec::player()],
            // Rule 701.23d: a search for just "a card" finds one if the
            // library has any.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
        .with_ability(Ability::gravestorm())
}
