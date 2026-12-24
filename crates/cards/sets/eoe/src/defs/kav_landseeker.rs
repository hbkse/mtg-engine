use crate::helpers::*;
use crate::ids::KAV_LANDSEEKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Kav Landseeker: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, create a Lander token. At the beginning of the end step on your next turn, sacrifice that token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAV_LANDSEEKER,
        "Kav Landseeker",
        "{3}{R}",
        &["Kavu", "Soldier"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("eoe", token_ids::LANDER), 1).named("created"),
                // Rule 603.7c: the delayed trigger refers to every token
                // created (two with a token doubler).
                Effect::delayed(
                    DelayedAt::EndStepOfYourNextTurn,
                    Effect::sacrifice(Objects::named("created")),
                ),
            ]),
        )
        .with_text("When this creature enters, create a Lander token. At the beginning of the end step on your next turn, sacrifice that token."),
    )
}
