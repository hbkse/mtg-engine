use crate::helpers::*;
use crate::ids::SPELL_SYPHON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spell Syphon: Counter target spell unless its controller pays {1} for each blue permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_SYPHON, "Spell Syphon", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 118.12: "unless its controller pays"; the amount is counted
        // as the payment is asked for (608.2h).
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: count(ObjectFilter::permanent().color(Color::Blue).you_control()),
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
