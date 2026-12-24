use crate::ids::YELLOWJACKET_HEARTLESS_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Yellowjacket, Heartless Marauder: Flying
// Whenever another Villain you control enters, Yellowjacket gets +1/+0 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YELLOWJACKET_HEARTLESS_MARAUDER,
        "Yellowjacket, Heartless Marauder",
        "{1}{B}",
        &["Human", "Rogue", "Villain"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Villain")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Lifelink),
            ]),
        )
        .with_text("Whenever another Villain you control enters, Yellowjacket gets +1/+0 and gains lifelink until end of turn."),
    )
}
