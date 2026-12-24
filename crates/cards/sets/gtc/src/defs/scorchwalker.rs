use crate::helpers::*;
use crate::ids::SCORCHWALKER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
// Scorchwalker: Bloodrush — {1}{R}{R}, Discard this card: Target attacking creature gets +5/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCORCHWALKER, "Scorchwalker", "{3}{R}", &["Elemental"], 5, 1)
    .with_ability(bloodrush(
        "{1}{R}{R}",
        Effect::pump(0, 5, 1),
        "Bloodrush — {1}{R}{R}, Discard this card: Target attacking creature gets +5/+1 until end of turn.",
    ))
}
