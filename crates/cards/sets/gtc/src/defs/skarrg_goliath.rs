use crate::helpers::*;
use crate::ids::SKARRG_GOLIATH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Skarrg Goliath: Trample
// Bloodrush — {5}{G}{G}, Discard this card: Target attacking creature gets +9/+9 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKARRG_GOLIATH, "Skarrg Goliath", "{6}{G}{G}", &["Beast"], 9, 9)
    .with_keywords(&[Keyword::Trample])
    .with_ability(bloodrush(
        "{5}{G}{G}",
        pump_and_grant(0, 9, 9, Keyword::Trample),
        "Bloodrush — {5}{G}{G}, Discard this card: Target attacking creature gets +9/+9 and gains trample until end of turn.",
    ))
}
