use crate::helpers::*;
use crate::ids::OPPRESSIVE_WILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::TargetSpec;

// Oppressive Will: Counter target spell unless its controller pays {1} for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OPPRESSIVE_WILL, "Oppressive Will", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: cards_in_your_hand(),
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
