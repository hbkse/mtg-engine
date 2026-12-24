use crate::ids::DIVEST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Divest: Target player reveals their hand. You choose an artifact or creature card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIVEST, "Divest", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand()
                .any_type(&[CardType::Artifact, CardType::Creature]),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
