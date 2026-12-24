use crate::helpers::*;
use crate::ids::SPIKETAIL_HATCHLING;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spiketail Hatchling: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Sacrifice this creature: Counter target spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKETAIL_HATCHLING,
        "Spiketail Hatchling",
        "{1}{U}",
        &["Drake"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::spell())],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("Sacrifice this creature: Counter target spell unless its controller pays {1}."),
    )
}
