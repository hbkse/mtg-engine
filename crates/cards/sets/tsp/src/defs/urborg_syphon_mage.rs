use crate::helpers::*;
use crate::ids::URBORG_SYPHON_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Urborg Syphon-Mage: {2}{B}, {T}, Discard a card: Each other player loses 2 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBORG_SYPHON_MAGE,
        "Urborg Syphon-Mage",
        "{2}{B}",
        &["Human", "Spellshaper"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}{B}")), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(2),
                }.named("life"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("life"),
                },
            ]),
        )
        .with_text("{2}{B}, {T}, Discard a card: Each other player loses 2 life. You gain life equal to the life lost this way."),
    )
}
