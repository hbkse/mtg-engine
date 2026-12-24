use crate::ids::ENCROACH;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Encroach: Target player reveals their hand. You choose a nonbasic land card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENCROACH, "Encroach", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
