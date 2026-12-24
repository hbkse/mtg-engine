use crate::helpers::*;
use crate::ids::EVERQUILL_PHOENIX;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Everquill Phoenix: Mutate {3}{R} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flying
// Whenever this creature mutates, create a red artifact token named Feather with "{1}, Sacrifice this token: Return target Phoenix card from your graveyard to the battlefield tapped."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVERQUILL_PHOENIX,
        "Everquill Phoenix",
        "{2}{R}{R}",
        &["Phoenix"],
        4,
        4,
    )
    .mutate("{3}{R}")
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::create_tokens(token("iko", token_ids::FEATHER), 1),
        )
        .with_text("Whenever this creature mutates, create a red artifact token named Feather with \"{1}, Sacrifice this token: Return target Phoenix card from your graveyard to the battlefield tapped.\""),
    )
}
