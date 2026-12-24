use crate::helpers::*;
use crate::ids::RHYSTIC_DELUGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Rhystic Deluge: {U}: Tap target creature unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RHYSTIC_DELUGE, "Rhystic Deluge", "{2}{U}").with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::creature()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Tap(Objects::Target(0)))),
            },
        )
        .with_text("{U}: Tap target creature unless its controller pays {1}."),
    )
}
