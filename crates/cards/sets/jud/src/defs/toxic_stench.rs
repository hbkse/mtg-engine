use crate::helpers::*;
use crate::ids::TOXIC_STENCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Toxic Stench: Target nonblack creature gets -1/-1 until end of turn.
// Threshold — If there are seven or more cards in your graveyard, instead destroy that creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TOXIC_STENCH, "Toxic Stench", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::if_else(
            threshold(),
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::pump(0, -1, -1),
        ),
    )
}
