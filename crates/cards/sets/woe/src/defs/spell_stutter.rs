use crate::helpers::*;
use crate::ids::SPELL_STUTTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spell Stutter: Counter target spell unless its controller pays {2} plus an additional {1} for each Faerie you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_STUTTER, "Spell Stutter", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 118.12: generic mana, counted as the cost is asked for.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: Amount::Plus(
                    Box::new(count(
                        ObjectFilter::permanent().subtype("Faerie").you_control(),
                    )),
                    2,
                ),
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
