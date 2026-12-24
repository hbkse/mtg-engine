use crate::helpers::*;
use crate::ids::WALLTOP_SENTRIES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Walltop Sentries: Reach, deathtouch
// When this creature dies, if there's a Lesson card in your graveyard, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALLTOP_SENTRIES,
        "Walltop Sentries",
        "{2}{G}",
        &["Human", "Soldier", "Ally"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Deathtouch])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_dies(),
            lessons(1),
            vec![],
            Effect::gain_life(2),
        )
        .with_text(
            "When this creature dies, if there's a Lesson card in your graveyard, you gain 2 life.",
        ),
    )
}
