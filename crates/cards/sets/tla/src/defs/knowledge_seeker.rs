use crate::helpers::*;
use crate::ids::KNOWLEDGE_SEEKER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Knowledge Seeker: Vigilance
// Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// When this creature dies, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNOWLEDGE_SEEKER,
        "Knowledge Seeker",
        "{1}{U}",
        &["Fox", "Spirit"],
        2,
        1,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on this creature.",
        ),
    )
    .with_ability(
        Ability::when_dies(create_clue())
            .with_text("When this creature dies, create a Clue token."),
    )
}
