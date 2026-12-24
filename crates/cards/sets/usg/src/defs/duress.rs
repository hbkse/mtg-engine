use crate::ids::DURESS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Duress: Target opponent reveals their hand. You choose a noncreature, nonland card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DURESS, "Duress", "{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand()
                .not_type(Land)
                .not_type(Creature),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
