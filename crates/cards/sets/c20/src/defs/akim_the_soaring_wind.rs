use crate::helpers::*;
use crate::ids::AKIM_THE_SOARING_WIND;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Akim, the Soaring Wind: Flying
// Whenever you create one or more tokens for the first time each turn, create a 1/1 white Bird creature token with flying.
// {3}{U}{R}{W}: Creature tokens you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKIM_THE_SOARING_WIND,
        "Akim, the Soaring Wind",
        "{2}{U}{R}{W}",
        &["Bird", "Dinosaur"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    // Rules 111.1, 111.2: a token enters only by being created, and the
    // player who creates it is its owner. 603.2c: once for all the tokens
    // created together, if none was created before them this turn.
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Entered)
                    .object(ObjectFilter::permanent().you_own().token(true))
                    // 111.13: a token that was the copy of a permanent spell
                    // isn't created.
                    .with(EventPredicate::Not(Box::new(EventPredicate::From(
                        FilterZone::Stack,
                    ))))
                    .nth(1),
            ),
            vec![],
            Effect::create_tokens(token("c20", token_ids::BIRD_1_1_WHITE), 1),
        )
        .with_text("Whenever you create one or more tokens for the first time each turn, create a 1/1 white Bird creature token with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}{R}{W}")],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().token(true)),
                Keyword::DoubleStrike,
            ),
        )
        .with_text("{3}{U}{R}{W}: Creature tokens you control gain double strike until end of turn."),
    )
}
