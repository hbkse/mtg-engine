use crate::helpers::*;
use crate::ids::VODALIAN_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Vodalian Mage: {U}, {T}: Counter target spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_MAGE,
        "Vodalian Mage",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::spell()],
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
        .with_text("{U}, {T}: Counter target spell unless its controller pays {1}."),
    )
}
