use crate::ids::VERDURAN_ENCHANTRESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Verduran Enchantress: Whenever you cast an enchantment spell, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDURAN_ENCHANTRESS,
        "Verduran Enchantress",
        "{1}{G}{G}",
        &["Human", "Druid"],
        0,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever you cast an enchantment spell, you may draw a card."),
    )
}
