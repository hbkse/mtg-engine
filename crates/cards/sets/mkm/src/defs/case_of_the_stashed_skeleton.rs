use crate::helpers::*;
use crate::ids::CASE_OF_THE_STASHED_SKELETON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Case of the Stashed Skeleton: When this Case enters, create a 2/1 black Skeleton creature token and suspect it. (It has menace and can't block.)
// To solve — You control no suspected Skeletons. (If unsolved, solve at the beginning of your end step.)
// Solved — {1}{B}, Sacrifice this Case: Search your library for a card, put it into your hand, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::case(CASE_OF_THE_STASHED_SKELETON, "Case of the Stashed Skeleton", "{1}{B}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("mkm", token_ids::SKELETON_2_1_BLACK), 1).named("created"),
                Effect::suspect(Objects::named("created")),
            ]))
            .with_text("When this Case enters, create a 2/1 black Skeleton creature token and suspect it. (It has menace and can't block.)"),
        )
        .to_solve(
            "You control no suspected Skeletons.",
            Condition::AmountEquals {
                amount: count(
                    ObjectFilter::permanent()
                        .subtype("Skeleton")
                        .you_control()
                        .suspected(true),
                ),
                n: 0,
            },
        )
        .solved(
            Ability::activated_sorcery(
                vec![mana("{1}{B}"), Cost::SacrificeThis],
                vec![],
                Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
            )
            .with_text("{1}{B}, Sacrifice this Case: Search your library for a card, put it into your hand, then shuffle. Activate only as a sorcery."),
        )
}
