use crate::helpers::*;
use crate::ids::DECISIVE_DENIAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Decisive Denial: Choose one —
// • Target creature you control fights target creature you don't control. (Each deals damage equal to its power to the other.)
// • Counter target noncreature spell unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DECISIVE_DENIAL, "Decisive Denial", "{G}{U}").modal(vec![
        (
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ),
        (
            vec![TargetSpec::noncreature_spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
    ])
}
