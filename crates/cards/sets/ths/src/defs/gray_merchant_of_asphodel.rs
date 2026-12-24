use crate::ids::GRAY_MERCHANT_OF_ASPHODEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Gray Merchant of Asphodel: When this creature enters, each opponent loses X life, where X is your devotion to black. You gain life equal to the life lost this way. (Each {B} in the mana costs of permanents you control counts toward your devotion to black.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAY_MERCHANT_OF_ASPHODEL,
        "Gray Merchant of Asphodel",
        "{3}{B}{B}",
        &["Zombie"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Devotion(vec![Color::Black]),
            }.named("life"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("life"),
            },
        ]))
        .with_text("When this creature enters, each opponent loses X life, where X is your devotion to black. You gain life equal to the life lost this way."),
    )
}
