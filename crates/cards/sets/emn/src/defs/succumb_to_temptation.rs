use crate::helpers::*;
use crate::ids::SUCCUMB_TO_TEMPTATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Succumb to Temptation: You draw two cards and you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUCCUMB_TO_TEMPTATION, "Succumb to Temptation", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
    )
}
