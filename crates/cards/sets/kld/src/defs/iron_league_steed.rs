use crate::ids::IRON_LEAGUE_STEED;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};

// Iron League Steed: Haste
// Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_LEAGUE_STEED,
        "Iron League Steed",
        "{4}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Haste])
    .with_ability(Ability::fabricate(1))
}
