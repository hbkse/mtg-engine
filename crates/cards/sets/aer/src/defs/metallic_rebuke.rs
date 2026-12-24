use crate::helpers::*;
use crate::ids::METALLIC_REBUKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Metallic Rebuke: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Counter target spell unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(METALLIC_REBUKE, "Metallic Rebuke", "{2}{U}")
        .with_ability(Ability::improvise())
        .spell(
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
}
