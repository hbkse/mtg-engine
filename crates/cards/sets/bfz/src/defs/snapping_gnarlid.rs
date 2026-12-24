use crate::helpers::*;
use crate::ids::SNAPPING_GNARLID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Snapping Gnarlid: Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNAPPING_GNARLID, "Snapping Gnarlid", "{1}{G}", &["Beast"], 2, 2)
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(1, 1))
                .with_text("Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn."),
        )
}
