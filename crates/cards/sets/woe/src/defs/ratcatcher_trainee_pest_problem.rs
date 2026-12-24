use crate::helpers::*;
use crate::ids::RATCATCHER_TRAINEE_PEST_PROBLEM;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Ratcatcher Trainee: During your turn, this creature has first strike.
// // Pest Problem: Create two 1/1 black Rat creature tokens with "This token can't block." (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RATCATCHER_TRAINEE_PEST_PROBLEM,
        "Ratcatcher Trainee",
        "{1}{R}",
        &["Human", "Peasant"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(FirstStrike)),
        },
    ))
    .with_adventure(
        CardDefinition::instant(RATCATCHER_TRAINEE_PEST_PROBLEM, "Pest Problem", "{2}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(
                    token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                    2,
                ),
            ),
    )
}
