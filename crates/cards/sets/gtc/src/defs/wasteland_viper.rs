use crate::helpers::*;
use crate::ids::WASTELAND_VIPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wasteland Viper: Deathtouch
// Bloodrush — {G}, Discard this card: Target attacking creature gets +1/+2 and gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WASTELAND_VIPER, "Wasteland Viper", "{G}", &["Snake"], 1, 2)
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(bloodrush(
        "{G}",
        pump_and_grant(0, 1, 2, Keyword::Deathtouch),
        "Bloodrush — {G}, Discard this card: Target attacking creature gets +1/+2 and gains deathtouch until end of turn.",
    ))
}
