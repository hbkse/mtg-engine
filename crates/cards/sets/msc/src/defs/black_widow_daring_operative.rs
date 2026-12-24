use crate::helpers::*;
use crate::ids::BLACK_WIDOW_DARING_OPERATIVE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Black Widow, Daring Operative: Menace (This creature can't be blocked except by two or more creatures.)
// When Black Widow enters, mill three cards. (Put the top three cards of your library into your graveyard.)
// Whenever Black Widow deals combat damage to a player, each opponent loses life equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_WIDOW_DARING_OPERATIVE,
        "Black Widow, Daring Operative",
        "{4}{B}",
        &["Human", "Spy", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When Black Widow enters, mill three cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: count(creature_card_in_your_graveyard()),
            },
        )
        .with_text("Whenever Black Widow deals combat damage to a player, each opponent loses life equal to the number of creature cards in your graveyard."),
    )
}
