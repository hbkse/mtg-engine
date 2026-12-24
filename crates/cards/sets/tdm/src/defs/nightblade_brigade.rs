use crate::ids::NIGHTBLADE_BRIGADE;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nightblade Brigade: Deathtouch
// Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.)
// When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTBLADE_BRIGADE,
        "Nightblade Brigade",
        "{2}{B}",
        &["Goblin", "Soldier"],
        1,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::mobilize(1))
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
}
