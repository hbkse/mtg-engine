use crate::ids::THASSAS_INTERVENTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thassa's Intervention: Choose one —
// • Look at the top X cards of your library. Put up to two of them into your hand and the rest on the bottom of your library in a random order.
// • Counter target spell unless its controller pays twice X.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THASSAS_INTERVENTION, "Thassa's Intervention", "{X}{U}{U}").modal(vec![
        (
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::X),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ),
        (
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount {
                    amount: Amount::Scaled(Box::new(Amount::X), 2),
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
    ])
}
