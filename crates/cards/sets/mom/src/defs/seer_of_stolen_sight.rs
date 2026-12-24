use crate::helpers::*;
use crate::ids::SEER_OF_STOLEN_SIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::FilterZone;

// Seer of Stolen Sight: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever one or more artifacts and/or creatures you control are put into a graveyard from the battlefield, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEER_OF_STOLEN_SIGHT,
        "Seer of Stolen Sight",
        "{2}{B}",
        &["Phyrexian", "Warlock"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the group put into graveyards at once.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Graveyard)
                    .object(artifact_or_creature().you_control()),
            ),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever one or more artifacts and/or creatures you control are put into a graveyard from the battlefield, surveil 1."),
    )
}
