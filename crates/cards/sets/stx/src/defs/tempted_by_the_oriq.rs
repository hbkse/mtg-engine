use crate::ids::TEMPTED_BY_THE_ORIQ;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tempted by the Oriq: For each opponent, gain control of up to one target creature or planeswalker that player controls with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPTED_BY_THE_ORIQ, "Tempted by the Oriq", "{1}{U}{U}{U}").spell(
        // Two players: one opponent, so one optional target.
        vec![
            TargetSpec::object(
                ObjectFilter::creature()
                    .with_type(CardType::Planeswalker)
                    .opponent_controls()
                    .max_mana_value(3),
            )
            .optional(),
        ],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}
