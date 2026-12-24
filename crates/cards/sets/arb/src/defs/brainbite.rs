use crate::ids::BRAINBITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Brainbite: Target opponent reveals their hand. You choose a card from it. That player discards that card.
// Draw a card.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::sorcery(BRAINBITE, "Brainbite", "{2}{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(their_hand())),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::draw(1),
        ]),
    )
}
