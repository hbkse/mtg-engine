use crate::ids::ENCHANTRESSS_PRESENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Enchantress's Presence: Whenever you cast an enchantment spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENCHANTRESSS_PRESENCE, "Enchantress's Presence", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast an enchantment spell, draw a card."),
        )
}
