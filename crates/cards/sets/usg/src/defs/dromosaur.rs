use crate::helpers::*;
use crate::ids::DROMOSAUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dromosaur: Whenever this creature blocks or becomes blocked, it gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROMOSAUR, "Dromosaur", "{2}{R}", &["Dinosaur"], 2, 3).with_ability(
        Ability::triggered(
            blocks_or_becomes_blocked(),
            vec![],
            Effect::pump_self(2, -2),
        )
        .with_text(
            "Whenever this creature blocks or becomes blocked, it gets +2/-2 until end of turn.",
        ),
    )
}
