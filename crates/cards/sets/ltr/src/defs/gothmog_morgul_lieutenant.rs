use crate::helpers::*;
use crate::ids::GOTHMOG_MORGUL_LIEUTENANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gothmog, Morgul Lieutenant: When Gothmog enters, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
// Creature tokens you control have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOTHMOG_MORGUL_LIEUTENANT,
        "Gothmog, Morgul Lieutenant",
        "{3}{B}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::amass_you("Orc", 1))
            .with_text("When Gothmog enters, amass Orcs 1."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().token(true),
        Keyword::Deathtouch,
    ))
}
