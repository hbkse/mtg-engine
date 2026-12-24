use crate::helpers::*;
use crate::ids::MAESTROS_DIABOLIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Maestros Diabolist: Deathtouch, haste
// Whenever this creature attacks, if you don't control a Devil token, create a tapped and attacking 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAESTROS_DIABOLIST,
        "Maestros Diabolist",
        "{U}{B}{R}",
        &["Vampire", "Warrior"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Deathtouch, Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Devil").token(true),
            ))),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("snc", token_ids::DEVIL), 1).tokens_tapped().named("created"),
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("Whenever this creature attacks, if you don't control a Devil token, create a tapped and attacking 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\""),
    )
}
