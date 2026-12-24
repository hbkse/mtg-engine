use crate::ids::THASSAS_REBUFF;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Thassa's Rebuff: Counter target spell unless its controller pays {X}, where X is your devotion to blue.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THASSAS_REBUFF, "Thassa's Rebuff", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: Amount::Devotion(vec![Color::Blue]),
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
