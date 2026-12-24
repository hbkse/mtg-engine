use crate::helpers::*;
use crate::ids::MONASTERY_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Monastery Mentor: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever you cast a noncreature spell, create a 1/1 white Monk creature token with prowess.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONASTERY_MENTOR,
        "Monastery Mentor",
        "{2}{W}",
        &["Human", "Monk"],
        2,
        2,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::create_tokens(token("mom", token_ids::MONK_1_1_WHITE), 1),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 white Monk creature token with prowess."),
    )
}
