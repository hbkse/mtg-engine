use crate::ids::BILBOS_BURGLARING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bilbo's Burglaring: For each opponent, gain control of up to one target artifact that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BILBOS_BURGLARING, "Bilbo's Burglaring", "{4}{U}{U}").spell(
        // Two players: one opponent, so one optional target.
        vec![
            TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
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
