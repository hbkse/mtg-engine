use crate::helpers::*;
use crate::ids::PROPAGATOR_DRONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Propagator Drone: Devoid (This card has no color.)
// Creature tokens you control have evolve. (They have "Whenever a creature you control enters, if it has greater power or toughness than this token, put a +1/+1 counter on this token." They see this creature enter.)
// {3}{G}: Create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROPAGATOR_DRONE,
        "Propagator Drone",
        "{1}{G}",
        &["Eldrazi", "Drone"],
        2,
        2,
    )
    .devoid()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().token(true),
        ability: Box::new(Ability::evolve()),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![],
            Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
        )
        .with_text("{3}{G}: Create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
    )
}
