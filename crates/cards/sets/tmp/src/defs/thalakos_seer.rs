use crate::ids::THALAKOS_SEER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thalakos Seer: Shadow (This creature can block or be blocked by only creatures with shadow.)
// When this creature leaves the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALAKOS_SEER,
        "Thalakos Seer",
        "{U}{U}",
        &["Thalakos", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(Trigger::this_leaves(), vec![], Effect::draw(1))
            .with_text("When this creature leaves the battlefield, draw a card."),
    )
}
