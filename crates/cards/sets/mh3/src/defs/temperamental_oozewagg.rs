use crate::helpers::*;
use crate::ids::TEMPERAMENTAL_OOZEWAGG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Temperamental Oozewagg: {2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// Modified creatures you control have trample. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPERAMENTAL_OOZEWAGG,
        "Temperamental Oozewagg",
        "{3}{G}",
        &["Ooze", "Brushwagg"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{G}")], vec![], Effect::adapt(2))
            .with_text("{2}{G}: Adapt 2."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().modified(true),
        Keyword::Trample,
    ))
}
