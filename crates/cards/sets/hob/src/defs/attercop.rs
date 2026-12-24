use crate::helpers::*;
use crate::ids::ATTERCOP;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Attercop: Reach, deathtouch
// Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ATTERCOP, "Attercop", "{1}{G}", &["Spider"], 2, 1)
        .with_keywords(&[Reach, Deathtouch])
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(1, 1)).with_text(
                "Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.",
            ),
        )
}
