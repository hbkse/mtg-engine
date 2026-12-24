use crate::helpers::*;
use crate::ids::ITLL_QUENCH_YA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// It'll Quench Ya!: Counter target spell unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ITLL_QUENCH_YA, "It'll Quench Ya!", "{1}{U}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
}
