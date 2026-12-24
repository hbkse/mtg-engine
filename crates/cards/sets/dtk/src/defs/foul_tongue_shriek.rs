use crate::helpers::*;
use crate::ids::FOUL_TONGUE_SHRIEK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Foul-Tongue Shriek: Target opponent loses 1 life for each attacking creature you control. You gain that much life.
pub fn card() -> CardDefinition {
    let n = || count(creatures_you_control().attacking());
    CardDefinition::instant(FOUL_TONGUE_SHRIEK, "Foul-Tongue Shriek", "{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: n(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: n(),
            },
        ]),
    )
}
