use crate::ids::PROGNOSTIC_SPHINX;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Prognostic Sphinx: Flying
// Discard a card: This creature gains hexproof until end of turn. Tap it.
// Whenever this creature attacks, scry 3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROGNOSTIC_SPHINX,
        "Prognostic Sphinx",
        "{3}{U}{U}",
        &["Sphinx"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Hexproof),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("Discard a card: This creature gains hexproof until end of turn. Tap it."),
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_attacks(),
            vec![],
            Effect::scry(3),
        )
        .with_text("Whenever this creature attacks, scry 3."),
    )
}
