use crate::ids::PSYCHIC_SYMBIONT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Psychic Symbiont: Flying
// When this creature enters, target opponent discards a card and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PSYCHIC_SYMBIONT,
        "Psychic Symbiont",
        "{4}{U}{B}",
        &["Nightmare", "Horror"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                },
                Effect::draw(1),
            ]),
        )
        .with_text(
            "When this creature enters, target opponent discards a card and you draw a card.",
        ),
    )
}
