use crate::ids::STARFLEET_SECURITY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Starfleet Security: Haste
// When this creature dies during your turn, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARFLEET_SECURITY,
        "Starfleet Security",
        "{R}",
        &["Human", "Officer"],
        1,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::YourTurn,
            vec![],
            Effect::investigate(),
        )
        .with_text("When this creature dies during your turn, investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
    )
}
