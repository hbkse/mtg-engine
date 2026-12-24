use crate::ids::BUTCHER_GHOUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Butcher Ghoul: Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BUTCHER_GHOUL, "Butcher Ghoul", "{1}{B}", &["Zombie"], 1, 1)
        .with_ability(Ability::undying())
}
