use crate::ids::DECOY_GAMBIT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Decoy Gambit: For each opponent, choose up to one target creature that player controls, then return that creature to its owner's hand unless its controller has you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DECOY_GAMBIT, "Decoy Gambit", "{2}{U}").spell(
        vec![
            TargetSpec::creature()
                .opponent_controls()
                .one_per_controller(),
        ],
        // Rules 118.12 / 118.12a: its controller chooses as this resolves;
        // one creature at most in a two-player game.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Perform {
                effect: Box::new(Effect::draw(1)),
                payable: None,
            },
            then: None,
            otherwise: Some(Box::new(Effect::ReturnToHand(Objects::EachTarget))),
        },
    )
}
