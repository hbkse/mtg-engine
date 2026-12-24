use crate::helpers::*;
use crate::ids::PENUMBRA_SPIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Penumbra Spider: Reach
// When this creature dies, create a 2/4 black Spider creature token with reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PENUMBRA_SPIDER,
        "Penumbra Spider",
        "{2}{G}{G}",
        &["Spider"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("tsp", token_ids::SPIDER_2_4_BLACK), 1),
        )
        .with_text("When this creature dies, create a 2/4 black Spider creature token with reach."),
    )
}
