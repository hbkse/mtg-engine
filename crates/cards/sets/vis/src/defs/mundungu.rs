use crate::helpers::*;
use crate::ids::MUNDUNGU;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Mundungu: {T}: Counter target spell unless its controller pays {1} and 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUNDUNGU,
        "Mundungu",
        "{1}{U}{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 1,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("{T}: Counter target spell unless its controller pays {1} and 1 life."),
    )
}
