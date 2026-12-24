use crate::helpers::*;
use crate::ids::SPIKETAIL_DRAKE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Spiketail Drake: Flying
// Sacrifice this creature: Counter target spell unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKETAIL_DRAKE,
        "Spiketail Drake",
        "{3}{U}{U}",
        &["Drake"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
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
        )
        .with_text("Sacrifice this creature: Counter target spell unless its controller pays {3}."),
    )
}
