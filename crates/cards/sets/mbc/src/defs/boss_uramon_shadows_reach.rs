use crate::helpers::*;
use crate::ids::BOSS_URAMON_SHADOWS_REACH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Boss Uramon, Shadow's Reach: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Attacking Ninjas and Rogues you control have deathtouch.
// Whenever one or more Ninjas and/or Rogues you control deal combat damage to a player, create a 1/1 black Rat Rogue creature token.
pub fn card() -> CardDefinition {
    let either = |base: ObjectFilter| {
        base.clone()
            .any_of(vec![base.clone().subtype("Ninja"), base.subtype("Rogue")])
            .you_control()
    };
    CardDefinition::creature(
        BOSS_URAMON_SHADOWS_REACH,
        "Boss Uramon, Shadow's Reach",
        "{3}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Shadow])
    .with_ability(Ability::grant(
        either(ObjectFilter::creature()).attacking(),
        Keyword::Deathtouch,
    ))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for simultaneous combat damage to a player.
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(either(ObjectFilter::permanent())),
            ),
            vec![],
            Effect::create_tokens(token("neo", token_ids::RAT_ROGUE), 1),
        )
        .with_text("Whenever one or more Ninjas and/or Rogues you control deal combat damage to a player, create a 1/1 black Rat Rogue creature token."),
    )
}
