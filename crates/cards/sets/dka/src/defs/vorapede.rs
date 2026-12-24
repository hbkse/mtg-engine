use crate::ids::VORAPEDE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Vorapede: Vigilance, trample
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VORAPEDE, "Vorapede", "{2}{G}{G}{G}", &["Insect"], 5, 4)
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
        .with_ability(Ability::undying())
}
