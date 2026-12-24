use crate::helpers::*;
use crate::ids::SHAPERS_SANCTUARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shapers' Sanctuary: Whenever a creature you control becomes the target of a spell or ability an opponent controls, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHAPERS_SANCTUARY, "Shapers' Sanctuary", "{G}").with_ability(
        Ability::triggered(
            Trigger::targeted(creatures_you_control(), Who::Opponent),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a creature you control becomes the target of a spell or ability an opponent controls, you may draw a card."),
    )
}
