use crate::helpers::*;
use crate::ids::MADAME_HYDRA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Madame Hydra: Whenever you cast a Villain spell, create a 2/1 black Villain creature token with menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MADAME_HYDRA,
        "Madame Hydra",
        "{2}{B}{R}",
        &["Human", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Villain")),
            vec![],
            Effect::create_tokens(token("msh", token_ids::VILLAIN), 1),
        )
        .with_text(
            "Whenever you cast a Villain spell, create a 2/1 black Villain creature token with menace.",
        ),
    )
}
