use crate::helpers::*;
use crate::ids::EXPERIMENTAL_CONFECTIONER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Experimental Confectioner: When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever you sacrifice a Food, create a 1/1 black Rat creature token with "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPERIMENTAL_CONFECTIONER,
        "Experimental Confectioner",
        "{2}{B}",
        &["Human", "Peasant"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("woe", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().subtype("Food").you_control()),
            vec![],
            Effect::create_tokens(
                token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                1,
            ),
        )
        .with_text("Whenever you sacrifice a Food, create a 1/1 black Rat creature token with \"This token can't block.\""),
    )
}
