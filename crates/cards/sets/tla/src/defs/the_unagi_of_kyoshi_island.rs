use crate::ids::THE_UNAGI_OF_KYOSHI_ISLAND;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ResolutionCost};

// The Unagi of Kyoshi Island: Flash
// Ward—Waterbend {4}. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}. They can tap their artifacts and creatures to help. Each one pays for {1}.)
// Whenever an opponent draws their second card each turn, you draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_UNAGI_OF_KYOSHI_ISLAND,
        "The Unagi of Kyoshi Island",
        "{3}{U}{U}",
        &["Serpent"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(Ability::ward_with(
        ResolutionCost::waterbend("{4}"),
        "Waterbend {4}.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, Some(2)),
            vec![],
            Effect::draw(2),
        )
        .with_text("Whenever an opponent draws their second card each turn, you draw two cards."),
    )
}
