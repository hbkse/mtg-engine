use crate::helpers::{mana, token};
use crate::ids::BLARING_RECRUITER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blaring Recruiter: Partner with Blaring Captain (When this creature enters, target player may put Blaring Captain into their hand from their library, then shuffle.)
// {2}{W}: Create a 1/1 white Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLARING_RECRUITER,
        "Blaring Recruiter",
        "{3}{W}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    // Rule 702.124j.
    .partner_with("Blaring Captain")
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::create_tokens(token("bbd", token_ids::WARRIOR_1_1_WHITE), 1),
        )
        .with_text("{2}{W}: Create a 1/1 white Warrior creature token."),
    )
}
