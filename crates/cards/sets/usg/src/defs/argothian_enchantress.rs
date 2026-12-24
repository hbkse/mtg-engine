use crate::ids::ARGOTHIAN_ENCHANTRESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Argothian Enchantress: Shroud (This creature can't be the target of spells or abilities.)
// Whenever you cast an enchantment spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGOTHIAN_ENCHANTRESS,
        "Argothian Enchantress",
        "{1}{G}",
        &["Human", "Druid"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Shroud])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Enchantment),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast an enchantment spell, draw a card."),
    )
}
