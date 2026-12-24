use crate::ids::DRAGONBACK_LANCER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Dragonback Lancer: Flying
// Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONBACK_LANCER,
        "Dragonback Lancer",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::mobilize(1))
}
