use crate::helpers::*;
use crate::ids::DAZZLING_DENIAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dazzling Denial: Counter target spell unless its controller pays {2}. If you control a Bird, counter that spell unless its controller pays {4} instead.
pub fn card() -> CardDefinition {
    // Rule 118.12: "unless its controller pays".
    let unless_pays = |mana: &str| Effect::PayOrElse {
        payer: PlayerRef::ControllerOfTarget(0),
        cost: ResolutionCost::Mana {
            mana: cost(mana),
            life: 0,
        },
        then: None,
        otherwise: Some(Box::new(Effect::counter(0))),
    };
    CardDefinition::instant(DAZZLING_DENIAL, "Dazzling Denial", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::if_else(
            you_control_one(ObjectFilter::permanent().subtype("Bird").you_control()),
            unless_pays("{4}"),
            unless_pays("{2}"),
        ),
    )
}
