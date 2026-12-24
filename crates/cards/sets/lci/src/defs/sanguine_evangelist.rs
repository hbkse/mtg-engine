use crate::helpers::*;
use crate::ids::SANGUINE_EVANGELIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sanguine Evangelist: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// When this creature enters or dies, create a 1/1 black Bat creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGUINE_EVANGELIST,
        "Sanguine Evangelist",
        "{2}{W}",
        &["Vampire", "Cleric"],
        2,
        1,
    )
    .with_ability(Ability::battle_cry())
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(token("lci", token_ids::BAT_1_1_BLACK), 1),
        )
        .with_text(
            "When this creature enters or dies, create a 1/1 black Bat creature token with flying.",
        ),
    )
}
