use crate::ids::SHOCK_BRIGADE;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;

// Shock Brigade: Menace (This creature can't be blocked except by two or more creatures.)
// Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHOCK_BRIGADE,
        "Shock Brigade",
        "{1}{R}",
        &["Goblin", "Soldier"],
        1,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::mobilize(1))
}
