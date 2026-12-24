use crate::helpers::*;
use crate::ids::BLESSED_SANCTUARY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Blessed Sanctuary: Prevent all noncombat damage that would be dealt to you and creatures you control.
// Whenever a nontoken creature you control enters, create a 2/2 white Unicorn creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLESSED_SANCTUARY, "Blessed Sanctuary", "{3}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: Some(false),
            to: Some(creatures_you_control()),
            to_player: Some(Who::You),
            from: None,
            amount: Default::default(),
            then: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().token(false)),
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token("Unicorn", &[Color::White], &["Unicorn"], 2, 2),
                    1,
                ),
            )
            .with_text("Whenever a nontoken creature you control enters, create a 2/2 white Unicorn creature token."),
        )
}
