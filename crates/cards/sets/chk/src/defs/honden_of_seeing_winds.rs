use crate::helpers::*;
use crate::ids::HONDEN_OF_SEEING_WINDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Honden of Seeing Winds: At the beginning of your upkeep, draw a card for each Shrine you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HONDEN_OF_SEEING_WINDS, "Honden of Seeing Winds", "{4}{U}")
        .with_subtypes(&["Shrine"])
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: shrines_you_control(),
                },
            )
            .with_text("At the beginning of your upkeep, draw a card for each Shrine you control."),
        )
}
