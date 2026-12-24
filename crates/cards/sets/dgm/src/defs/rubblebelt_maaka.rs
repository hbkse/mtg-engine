use crate::helpers::*;
use crate::ids::RUBBLEBELT_MAAKA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rubblebelt Maaka: Bloodrush — {R}, Discard this card: Target attacking creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUBBLEBELT_MAAKA, "Rubblebelt Maaka", "{3}{R}", &["Cat"], 3, 3)
        .with_ability(bloodrush(
            "{R}",
            Effect::pump(0, 3, 3),
            "Bloodrush — {R}, Discard this card: Target attacking creature gets +3/+3 until end of turn.",
        ))
}
