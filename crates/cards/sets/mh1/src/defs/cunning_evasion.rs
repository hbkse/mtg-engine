use crate::helpers::*;
use crate::ids::CUNNING_EVASION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cunning Evasion: Whenever a creature you control becomes blocked, you may return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CUNNING_EVASION, "Cunning Evasion", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: creatures_you_control(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Triggering)),
            },
        )
        .with_text("Whenever a creature you control becomes blocked, you may return it to its owner's hand."),
    )
}
