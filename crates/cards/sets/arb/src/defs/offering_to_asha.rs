use crate::ids::OFFERING_TO_ASHA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Offering to Asha: Counter target spell unless its controller pays {4}. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OFFERING_TO_ASHA, "Offering to Asha", "{2}{W}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            // Rule 118.12.
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount {
                    amount: Amount::Fixed(4),
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            Effect::gain_life(4),
        ]),
    )
}
