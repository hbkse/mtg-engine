use crate::ids::TOURACHS_CANTICLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tourach's Canticle: Target opponent reveals their hand. You choose a card from it. That player discards that card, then discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOURACHS_CANTICLE, "Tourach's Canticle", "{3}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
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
            Effect::DiscardAtRandom {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
