use crate::helpers::*;
use crate::ids::CONFOUNDING_RIDDLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Confounding Riddle: Choose one —
// • Look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard.
// • Counter target spell unless its controller pays {4}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONFOUNDING_RIDDLE, "Confounding Riddle", "{2}{U}").modal(vec![
        (
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ),
        (
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{4}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
    ])
}
