use crate::helpers::*;
use crate::ids::ARASTA_OF_THE_ENDLESS_WEB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Arasta of the Endless Web: Reach
// Whenever an opponent casts an instant or sorcery spell, create a 1/2 green Spider creature token with reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARASTA_OF_THE_ENDLESS_WEB,
        "Arasta of the Endless Web",
        "{2}{G}{G}",
        &["Spider"],
        3,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            vec![],
            Effect::create_tokens(token("thb", token_ids::SPIDER_1_2_GREEN), 1),
        )
        .with_text("Whenever an opponent casts an instant or sorcery spell, create a 1/2 green Spider creature token with reach."),
    )
}
