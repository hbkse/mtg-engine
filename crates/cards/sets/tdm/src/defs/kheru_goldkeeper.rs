use crate::helpers::*;
use crate::ids::KHERU_GOLDKEEPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Kheru Goldkeeper: Flying
// Whenever one or more cards leave your graveyard during your turn, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Renew — {2}{B}{G}{U}, Exile this card from your graveyard: Put two +1/+1 counters and a flying counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHERU_GOLDKEEPER,
        "Kheru Goldkeeper",
        "{1}{B}{G}{U}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(cards_leave_your_graveyard()),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::create_tokens(token("tdm", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more cards leave your graveyard during your turn, create a Treasure token."),
    )
    .with_ability(renew(
        "{2}{B}{G}{U}",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            put_counters(Objects::Target(0), named("flying"), 1),
        ]),
        "Renew — {2}{B}{G}{U}, Exile this card from your graveyard: Put two +1/+1 counters and a flying counter on target creature. Activate only as a sorcery.",
    ))
}
