use crate::helpers::*;
use crate::ids::SCAB_CLAN_CHARGER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
// Scab-Clan Charger: Bloodrush — {1}{G}, Discard this card: Target attacking creature gets +2/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCAB_CLAN_CHARGER, "Scab-Clan Charger", "{3}{G}", &["Centaur", "Warrior"], 2, 4)
    .with_ability(bloodrush(
        "{1}{G}",
        Effect::pump(0, 2, 4),
        "Bloodrush — {1}{G}, Discard this card: Target attacking creature gets +2/+4 until end of turn.",
    ))
}
