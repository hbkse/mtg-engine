use crate::helpers::*;
use crate::ids::BRED_FOR_THE_HUNT;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Bred for the Hunt: Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRED_FOR_THE_HUNT, "Bred for the Hunt", "{1}{G}{U}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, you may draw a card."),
    )
}
