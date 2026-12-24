use crate::helpers::*;
use crate::ids::SLAUGHTERHORN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
// Slaughterhorn: Bloodrush — {G}, Discard this card: Target attacking creature gets +3/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLAUGHTERHORN, "Slaughterhorn", "{2}{G}", &["Beast"], 3, 2)
    .with_ability(bloodrush(
        "{G}",
        Effect::pump(0, 3, 2),
        "Bloodrush — {G}, Discard this card: Target attacking creature gets +3/+2 until end of turn.",
    ))
}
