use crate::helpers::*;
use crate::ids::WRECKING_OGRE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wrecking Ogre: Double strike
// Bloodrush — {3}{R}{R}, Discard this card: Target attacking creature gets +3/+3 and gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WRECKING_OGRE, "Wrecking Ogre", "{4}{R}", &["Ogre", "Warrior"], 3, 3)
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(bloodrush(
        "{3}{R}{R}",
        pump_and_grant(0, 3, 3, Keyword::DoubleStrike),
        "Bloodrush — {3}{R}{R}, Discard this card: Target attacking creature gets +3/+3 and gains double strike until end of turn.",
    ))
}
