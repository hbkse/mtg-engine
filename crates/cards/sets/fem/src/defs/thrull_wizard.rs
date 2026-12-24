use crate::helpers::*;
use crate::ids::THRULL_WIZARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thrull Wizard: {1}{B}: Counter target black spell unless that spell's controller pays {B} or {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRULL_WIZARD,
        "Thrull Wizard",
        "{2}{B}",
        &["Thrull", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::spell().color(Color::Black),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::OneOf(vec![
                    ResolutionCost::Mana {
                        mana: cost("{B}"),
                        life: 0,
                    },
                    ResolutionCost::Mana {
                        mana: cost("{3}"),
                        life: 0,
                    },
                ]),
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text(
            "{1}{B}: Counter target black spell unless that spell's controller pays {B} or {3}.",
        ),
    )
}
