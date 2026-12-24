use crate::ids::SATYR_ENCHANTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Satyr Enchanter: Whenever you cast an enchantment spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SATYR_ENCHANTER,
        "Satyr Enchanter",
        "{1}{G}{W}",
        &["Satyr", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast an enchantment spell, draw a card."),
    )
}
