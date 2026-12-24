use crate::helpers::*;
use crate::ids::GRASPING_TENTACLES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grasping Tentacles: Target opponent mills eight cards. You may put an artifact card from that player's graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRASPING_TENTACLES, "Grasping Tentacles", "{1}{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(8),
            },
            // Any artifact card in that graveyard, milled this way or not.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
