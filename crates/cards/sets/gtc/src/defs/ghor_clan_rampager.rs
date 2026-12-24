use crate::helpers::*;
use crate::ids::GHOR_CLAN_RAMPAGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Ghor-Clan Rampager: Trample
// Bloodrush — {R}{G}, Discard this card: Target attacking creature gets +4/+4 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHOR_CLAN_RAMPAGER, "Ghor-Clan Rampager", "{2}{R}{G}", &["Beast"], 4, 4)
    .with_keywords(&[Keyword::Trample])
    .with_ability(bloodrush(
        "{R}{G}",
        pump_and_grant(0, 4, 4, Keyword::Trample),
        "Bloodrush — {R}{G}, Discard this card: Target attacking creature gets +4/+4 and gains trample until end of turn.",
    ))
}
