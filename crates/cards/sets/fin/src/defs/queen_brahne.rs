use crate::helpers::*;
use crate::ids::QUEEN_BRAHNE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Queen Brahne: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever Queen Brahne attacks, create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUEEN_BRAHNE,
        "Queen Brahne",
        "{2}{R}",
        &["Human", "Noble"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens(token("fin", token_ids::WIZARD_0_1_BLACK), 1),
        )
        .with_text("Whenever Queen Brahne attacks, create a 0/1 black Wizard creature token with \"Whenever you cast a noncreature spell, this token deals 1 damage to each opponent.\""),
    )
}
