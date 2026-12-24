use crate::helpers::*;
use crate::ids::LEYLINE_OF_VITALITY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Leyline of Vitality: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Creatures you control get +0/+1.
// Whenever a creature you control enters, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_VITALITY, "Leyline of Vitality", "{2}{G}{G}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        .with_ability(Ability::anthem(creatures_you_control(), 0, 1))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::gain_life(1)),
                },
            )
            .with_text("Whenever a creature you control enters, you may gain 1 life."),
        )
}
