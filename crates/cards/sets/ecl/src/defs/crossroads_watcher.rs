use crate::helpers::*;
use crate::ids::CROSSROADS_WATCHER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Crossroads Watcher: Trample
// Whenever another creature you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROSSROADS_WATCHER,
        "Crossroads Watcher",
        "{2}{G}",
        &["Kithkin", "Ranger"],
        3,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text(
            "Whenever another creature you control enters, this creature gets +1/+0 until end of turn.",
        ),
    )
}
