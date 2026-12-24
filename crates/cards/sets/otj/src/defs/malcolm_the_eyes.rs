use crate::ids::MALCOLM_THE_EYES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Malcolm, the Eyes: Flying, haste
// Whenever you cast your second spell each turn, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALCOLM_THE_EYES,
        "Malcolm, the Eyes",
        "{U}{R}",
        &["Siren", "Pirate"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever you cast your second spell each turn, investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
    )
}
