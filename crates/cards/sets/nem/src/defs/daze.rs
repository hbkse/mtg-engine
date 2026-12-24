use crate::helpers::*;
use crate::ids::DAZE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Daze: You may return an Island you control to its owner's hand rather than pay this spell's mana cost.
// Counter target spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DAZE, "Daze", "{1}{U}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::ReturnMatching {
                filter: ObjectFilter::permanent().subtype("Island").you_control(),
                count: 1,
            }],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::spell()],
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
}
