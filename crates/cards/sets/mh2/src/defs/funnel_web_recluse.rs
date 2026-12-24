use crate::ids::FUNNEL_WEB_RECLUSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Funnel-Web Recluse: Reach
// Morbid — When this creature enters, if a creature died this turn, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUNNEL_WEB_RECLUSE,
        "Funnel-Web Recluse",
        "{4}{G}",
        &["Spider"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::investigate(),
        )
        .with_text(
            "Morbid — When this creature enters, if a creature died this turn, investigate.",
        ),
    )
}
