use crate::helpers::*;
use crate::ids::STARLIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Starlight: You gain 3 life for each black creature target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STARLIGHT, "Starlight", "{1}{W}").spell(
        vec![TargetSpec::opponent()],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::creature()
                        .color(Color::Black)
                        .controlled_by(ControllerFilter::TargetPlayer(0)),
                )),
                3,
            ),
        },
    )
}
