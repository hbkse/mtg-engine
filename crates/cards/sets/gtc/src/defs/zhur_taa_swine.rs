use crate::helpers::*;
use crate::ids::ZHUR_TAA_SWINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
// Zhur-Taa Swine: Bloodrush — {1}{R}{G}, Discard this card: Target attacking creature gets +5/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZHUR_TAA_SWINE, "Zhur-Taa Swine", "{3}{R}{G}", &["Boar"], 5, 4)
    .with_ability(bloodrush(
        "{1}{R}{G}",
        Effect::pump(0, 5, 4),
        "Bloodrush — {1}{R}{G}, Discard this card: Target attacking creature gets +5/+4 until end of turn.",
    ))
}
