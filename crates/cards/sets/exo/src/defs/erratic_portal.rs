use crate::helpers::*;
use crate::ids::ERRATIC_PORTAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Erratic Portal: {1}, {T}: Return target creature to its owner's hand unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ERRATIC_PORTAL, "Erratic Portal", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))),
            },
        )
        .with_text(
            "{1}, {T}: Return target creature to its owner's hand unless its controller pays {1}.",
        ),
    )
}
