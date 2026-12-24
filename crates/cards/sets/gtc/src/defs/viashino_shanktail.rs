use crate::helpers::*;
use crate::ids::VIASHINO_SHANKTAIL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Viashino Shanktail: First strike
// Bloodrush — {2}{R}, Discard this card: Target attacking creature gets +3/+1 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIASHINO_SHANKTAIL, "Viashino Shanktail", "{3}{R}", &["Lizard", "Warrior"], 3, 1)
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(bloodrush(
        "{2}{R}",
        pump_and_grant(0, 3, 1, Keyword::FirstStrike),
        "Bloodrush — {2}{R}, Discard this card: Target attacking creature gets +3/+1 and gains first strike until end of turn.",
    ))
}
