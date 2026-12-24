use crate::ids::IMPERIAL_HULLBREACHERS;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Imperial Hullbreachers: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Flying
// Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIAL_HULLBREACHERS,
        "Imperial Hullbreachers",
        "{2}{W}",
        &["Klingon", "Warrior"],
        2,
        2,
    )
    .squad("{2}")
    .with_keywords(&[Flying])
    .with_ability(Ability::battle_cry())
}
