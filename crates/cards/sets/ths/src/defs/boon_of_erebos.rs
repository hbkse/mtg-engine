use crate::ids::BOON_OF_EREBOS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Boon of Erebos: Target creature gets +2/+0 until end of turn. Regenerate it. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOON_OF_EREBOS, "Boon of Erebos", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::regenerate(Objects::Target(0)),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
