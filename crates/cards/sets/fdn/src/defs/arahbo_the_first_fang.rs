use crate::helpers::*;
use crate::ids::ARAHBO_THE_FIRST_FANG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Arahbo, the First Fang: Other Cats you control get +1/+1. Whenever Arahbo or another nontoken Cat you control enters, create a 1/1 white Cat creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARAHBO_THE_FIRST_FANG,
        "Arahbo, the First Fang",
        "{2}{W}",
        &["Cat", "Avatar"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Cat")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(Ability::triggered(
        // "Nontoken" qualifies only the other Cats: a token copy of Arahbo
        // triggers its own ability.
        Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent()
                .subtype("Cat")
                .token(false)
                .other(),
        ])),
        vec![],
        Effect::create_tokens(token("fdn", token_ids::CAT_1_1_WHITE), 1),
    ).with_text("Whenever Arahbo or another nontoken Cat you control enters, create a 1/1 white Cat creature token."))
}
