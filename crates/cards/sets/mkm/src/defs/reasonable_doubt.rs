use crate::helpers::cost;
use crate::ids::REASONABLE_DOUBT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Reasonable Doubt: Counter target spell unless its controller pays {2}.
// Suspect up to one target creature. (A suspected creature has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REASONABLE_DOUBT, "Reasonable Doubt", "{1}{U}").spell(
        vec![TargetSpec::spell(), TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            Effect::suspect(Objects::Target(1)),
        ]),
    )
}
