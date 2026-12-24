use crate::ids::HEROES_REUNION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Heroes' Reunion: Target player gains 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEROES_REUNION, "Heroes' Reunion", "{G}{W}").spell(
        vec![TargetSpec::player()],
        Effect::GainLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(7),
        },
    )
}
