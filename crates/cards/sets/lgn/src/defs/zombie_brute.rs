use crate::ids::ZOMBIE_BRUTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Zombie Brute: Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Zombie card you reveal in your hand.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOMBIE_BRUTE, "Zombie Brute", "{6}{B}", &["Zombie"], 5, 4)
        .with_ability(Ability::amplify(1))
        .with_keywords(&[Keyword::Trample])
}
