use crate::helpers::*;
use crate::ids::TRUMPETING_GNARR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Trumpeting Gnarr: Mutate {3}{G/U}{G/U} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, create a 3/3 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUMPETING_GNARR,
        "Trumpeting Gnarr",
        "{1}{G}{U}",
        &["Beast"],
        3,
        3,
    )
    .mutate("{3}{G/U}{G/U}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::create_tokens(token("iko", token_ids::BEAST_3_3_GREEN), 1),
        )
        .with_text("Whenever this creature mutates, create a 3/3 green Beast creature token."),
    )
}
