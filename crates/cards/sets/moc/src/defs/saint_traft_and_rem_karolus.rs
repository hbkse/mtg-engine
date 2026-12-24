use crate::helpers::*;
use crate::ids::SAINT_TRAFT_AND_REM_KAROLUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Saint Traft and Rem Karolus: Whenever Saint Traft and Rem Karolus becomes tapped, create a 1/1 red Human creature token if this is the first time this ability has resolved this turn. If it's the second time, create a 1/1 blue Spirit creature token with flying. If it's the third time, create a 4/4 white Angel creature token with flying.
// Whenever you cast a spell that has convoke, untap Saint Traft and Rem Karolus.
pub fn card() -> CardDefinition {
    let time = |n: i32, token: CardDefinition| {
        Effect::when(
            Condition::AmountEquals {
                amount: Amount::ThisAbilityResolutionsThisTurn,
                n,
            },
            Effect::create_tokens(token, 1),
        )
    };
    CardDefinition::creature(
        SAINT_TRAFT_AND_REM_KAROLUS,
        "Saint Traft and Rem Karolus",
        "{U}{R}{W}",
        &["Spirit", "Human"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                time(1, token("moc", token_ids::HUMAN_1_1_RED)),
                time(2, token("moc", token_ids::SPIRIT_1_1_BLUE)),
                time(3, token("moc", token_ids::ANGEL_4_4_WHITE_FLYING)),
            ]),
        )
        .with_text("Whenever Saint Traft and Rem Karolus becomes tapped, create a 1/1 red Human creature token if this is the first time this ability has resolved this turn. If it's the second time, create a 1/1 blue Spirit creature token with flying. If it's the third time, create a 4/4 white Angel creature token with flying."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_keyword(Keyword::Convoke)),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a spell that has convoke, untap Saint Traft and Rem Karolus."),
    )
}
