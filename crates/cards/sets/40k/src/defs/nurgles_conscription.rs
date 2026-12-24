use crate::ids::NURGLES_CONSCRIPTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Nurgle's Conscription: Put target creature card from an opponent's graveyard onto the battlefield tapped under your control, then exile that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NURGLES_CONSCRIPTION, "Nurgle's Conscription", "{4}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .owned_by(ControllerFilter::Opponent),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            )),
        ]),
    )
}
