use crate::ids::BLATANT_THIEVERY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blatant Thievery: For each opponent, gain control of target permanent that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLATANT_THIEVERY, "Blatant Thievery", "{4}{U}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().opponent_controls(),
        )],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}
