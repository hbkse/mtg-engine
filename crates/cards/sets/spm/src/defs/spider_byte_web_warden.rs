use crate::helpers::*;
use crate::ids::SPIDER_BYTE_WEB_WARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spider-Byte, Web Warden: When Spider-Byte enters, return up to one target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_BYTE_WEB_WARDEN,
        "Spider-Byte, Web Warden",
        "{2}{U}",
        &["Spider", "Avatar", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When Spider-Byte enters, return up to one target nonland permanent to its owner's hand.",
        ),
    )
}
