use crate::ids::TWO_HEADED_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Two-Headed Hellkite: Flying, menace, haste
// Whenever this creature attacks, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWO_HEADED_HELLKITE,
        "Two-Headed Hellkite",
        "{1}{W}{U}{B}{R}{G}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Menace, Keyword::Haste])
    .with_ability(
        Ability::when_attacks(Effect::draw(2))
            .with_text("Whenever this creature attacks, draw two cards."),
    )
}
