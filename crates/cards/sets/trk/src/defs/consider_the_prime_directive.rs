use crate::helpers::*;
use crate::ids::CONSIDER_THE_PRIME_DIRECTIVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Consider the Prime Directive: Choose one —
// • Interfere — Counter target spell unless its controller pays {3}.
// • Observe — Tap up to one target creature and put a stun counter on it. Draw a card. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        CONSIDER_THE_PRIME_DIRECTIVE,
        "Consider the Prime Directive",
        "{2}{U}",
    )
    .modal(vec![
        (
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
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
        (
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![tap_and_stun(Objects::Target(0)), Effect::draw(1)]),
        ),
    ])
}
