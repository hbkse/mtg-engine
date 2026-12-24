use crate::helpers::*;
use crate::ids::EXERT_INFLUENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Exert Influence: Converge — Gain control of target creature if its power is less than or equal to the number of colors of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXERT_INFLUENCE, "Exert Influence", "{4}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().max_power_amount(colors_spent()),
            },
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        ),
    )
}
