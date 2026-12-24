use crate::ids::INDENTURED_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Indentured Djinn: Flying
// When this creature enters, each other player may draw up to three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDENTURED_DJINN,
        "Indentured Djinn",
        "{1}{U}{U}",
        &["Djinn"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Rule 101.4: each opponent chooses how many, up to three.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::ChoiceOf(
                        (0..=3)
                            .map(|n| Effect::DrawCards {
                                player: PlayerRef::ThatPlayer,
                                count: Amount::Fixed(n),
                            })
                            .collect(),
                    )),
                }),
            },
        )
        .with_text("When this creature enters, each other player may draw up to three cards."),
    )
}
