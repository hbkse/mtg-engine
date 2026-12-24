use crate::helpers::*;
use crate::ids::VINDICTIVE_WARDEN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Vindictive Warden: Menace (This creature can't be blocked except by two or more creatures.)
// Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// {3}: This creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINDICTIVE_WARDEN,
        "Vindictive Warden",
        "{2}{B/R}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::firebending(1))
    .with_ability(
        Ability::activated(vec![mana("{3}")], vec![], damage_each_opponent(1))
            .with_text("{3}: This creature deals 1 damage to each opponent."),
    )
}
