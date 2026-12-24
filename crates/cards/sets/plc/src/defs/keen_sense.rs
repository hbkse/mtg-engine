use crate::ids::KEEN_SENSE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Keen Sense: Enchant creature
// Whenever enchanted creature deals damage to an opponent, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(KEEN_SENSE, "Keen Sense", "{G}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever enchanted creature deals damage to an opponent, you may draw a card."),
    )
}
