use crate::helpers::*;
use crate::ids::ODRIC_BLOOD_CURSED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Odric, Blood-Cursed: When Odric enters, create X Blood tokens, where X is the number of abilities from among flying, first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance found among creatures you control. (Count each ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ODRIC_BLOOD_CURSED,
        "Odric, Blood-Cursed",
        "{1}{R}{W}",
        &["Vampire", "Soldier"],
        3,
        3,
    )
    .legendary()
    // Rules 702.1 / 107.1: each ability counted once.
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("vow", token_ids::BLOOD),
                Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::KeywordsAmong(vec![
                        Flying,
                        FirstStrike,
                        DoubleStrike,
                        Deathtouch,
                        Haste,
                        Hexproof,
                        Indestructible,
                        Lifelink,
                        Menace,
                        Reach,
                        Trample,
                        Vigilance,
                    ]),
                },
            ),
        )
        .with_text("When Odric enters, create X Blood tokens, where X is the number of abilities from among flying, first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance found among creatures you control."),
    )
}
