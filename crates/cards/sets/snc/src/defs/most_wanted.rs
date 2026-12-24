use crate::helpers::*;
use crate::ids::MOST_WANTED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Most Wanted: Flash
// Enchant creature
// Enchanted creature gets +2/+1.
// When enchanted creature dies, create two Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MOST_WANTED,
        "Most Wanted",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::create_tokens(token("snc", token_ids::TREASURE), 2),
        )
        .with_text("When enchanted creature dies, create two Treasure tokens."),
    )
}
