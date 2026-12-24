use crate::helpers::mana;
use crate::ids::FAERIE_MASTERMIND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Faerie Mastermind: Flash
// Flying
// Whenever an opponent draws their second card each turn, you draw a card.
// {3}{U}: Each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_MASTERMIND,
        "Faerie Mastermind",
        "{1}{U}",
        &["Faerie", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, Some(2)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent draws their second card each turn, you draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("{3}{U}: Each player draws a card."),
    )
}
