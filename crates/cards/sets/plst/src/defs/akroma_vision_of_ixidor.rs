use crate::helpers::*;
use crate::ids::AKROMA_VISION_OF_IXIDOR;
use mtg_engine_core::ability::{Ability, Keyword, KeywordAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Akroma, Vision of Ixidor: Flying, first strike, vigilance, trample
// At the beginning of each combat, until end of turn, each other creature you control gets +1/+1 if it has flying, +1/+1 if it has first strike, and so on for double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, vigilance, and partner.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    // Rule 608.2h: how many of them each creature has, counted once for all
    // of them as the ability resolves.
    let keywords = Amount::Aggregate {
        over: Objects::Affected,
        what: Aggregate::KeywordsAmong(vec![
            Keyword::Flying,
            Keyword::FirstStrike,
            Keyword::DoubleStrike,
            Keyword::Deathtouch,
            Keyword::Haste,
            Keyword::Hexproof,
            Keyword::Indestructible,
            Keyword::Lifelink,
            Keyword::Menace,
            Keyword::Reach,
            Keyword::Trample,
            Keyword::Vigilance,
            // Rule 702.124n: any "partner", but not choose a Background or
            // Doctor's companion.
            Keyword::Partner,
        ]),
    };
    // Rule 702.16a: protection from anything, once however many.
    let protection = count(
        ObjectFilter::creature()
            .among(Objects::Affected)
            .with_keyword_ability(KeywordAbility::Protection, true),
    );
    let bonus = Amount::Minus(
        Box::new(keywords),
        Box::new(Amount::Scaled(Box::new(protection), -1)),
    );
    CardDefinition::creature(
        AKROMA_VISION_OF_IXIDOR,
        "Akroma, Vision of Ixidor",
        "{5}{W}{W}",
        &["Angel"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Partner,
    ])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().other()),
                power: bonus.clone(),
                toughness: bonus,
            },
        )
        .with_text("At the beginning of each combat, until end of turn, each other creature you control gets +1/+1 if it has flying, +1/+1 if it has first strike, and so on for double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, vigilance, and partner."),
    )
}
