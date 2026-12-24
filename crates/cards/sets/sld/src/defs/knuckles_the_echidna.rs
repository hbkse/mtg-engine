use crate::helpers::*;
use crate::ids::KNUCKLES_THE_ECHIDNA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Knuckles the Echidna: Double strike, trample, haste
// Whenever one or more creatures you control deal combat damage to a player, create a Treasure token.
// Treasure Hunter — At the beginning of your upkeep, if you control thirty or more artifacts, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KNUCKLES_THE_ECHIDNA, "Knuckles the Echidna", "{2}{R}{R}", &["Echidna", "Warrior"], 2, 4)
        .legendary()
        .with_keywords(&[Keyword::DoubleStrike, Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(creatures_you_control()),
                ),
                vec![],
                Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
            )
            .with_text("Whenever one or more creatures you control deal combat damage to a player, create a Treasure token."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                control_at_least(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    30,
                ),
                vec![],
                Effect::win_the_game(),
            )
            .with_text("Treasure Hunter — At the beginning of your upkeep, if you control thirty or more artifacts, you win the game."),
        )
}
