use crate::helpers::*;
use crate::ids::HERO_OF_PRECINCT_ONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hero of Precinct One: Whenever you cast a multicolored spell, create a 1/1 white Human creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_PRECINCT_ONE,
        "Hero of Precinct One",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            vec![],
            Effect::create_tokens(token("rna", token_ids::HUMAN_1_1_WHITE), 1),
        )
        .with_text(
            "Whenever you cast a multicolored spell, create a 1/1 white Human creature token.",
        ),
    )
}
