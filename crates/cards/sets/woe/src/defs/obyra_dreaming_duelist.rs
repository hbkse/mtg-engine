use crate::helpers::*;
use crate::ids::OBYRA_DREAMING_DUELIST;
use mtg_engine_core::ability::Keyword::{Flash, Flying};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Obyra, Dreaming Duelist: Flash
// Flying
// Whenever another Faerie you control enters, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBYRA_DREAMING_DUELIST,
        "Obyra, Dreaming Duelist",
        "{U}{B}",
        &["Faerie", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Faerie")
                    .you_control()
                    .other(),
            ),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever another Faerie you control enters, each opponent loses 1 life."),
    )
}
