use crate::helpers::*;
use crate::ids::AGENT_OF_THE_IRON_THRONE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;

// Agent of the Iron Throne: Commander creatures you own have "Whenever an artifact or creature you control is put into a graveyard from the battlefield, each opponent loses 1 life."
pub fn card() -> CardDefinition {
    background(AGENT_OF_THE_IRON_THRONE, "Agent of the Iron Throne", "{2}{B}").with_ability(commander_creatures_have(
    Ability::triggered(
        Trigger::put_into_graveyard_from(
            artifact_or_creature().you_control(),
            FilterZone::Battlefield,
        ),
        vec![],
        lose(1, PlayerRef::EachOpponent),
    )
    .with_text("Whenever an artifact or creature you control is put into a graveyard from the battlefield, each opponent loses 1 life."),
))
}
