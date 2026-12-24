use crate::helpers::*;
use crate::ids::QUEEN_MARCHESA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Queen Marchesa: Deathtouch, haste
// When Queen Marchesa enters, you become the monarch.
// At the beginning of your upkeep, if an opponent is the monarch, create a 1/1 black Assassin creature token with deathtouch and haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUEEN_MARCHESA,
        "Queen Marchesa",
        "{1}{R}{W}{B}",
        &["Human", "Assassin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When Queen Marchesa enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::is_the_monarch(PlayerRef::EachOpponent),
            vec![],
            Effect::create_tokens(
                token("cn2", token_ids::ASSASSIN_1_1_BLACK_DEATHTOUCH_HASTE),
                1,
            ),
        )
        .with_text("At the beginning of your upkeep, if an opponent is the monarch, create a 1/1 black Assassin creature token with deathtouch and haste."),
    )
}
