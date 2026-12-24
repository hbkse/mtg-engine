use crate::ids::ACT_OF_HEROISM;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Act of Heroism: Untap target creature. It gets +2/+2 until end of turn and can block an additional creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACT_OF_HEROISM, "Act of Heroism", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 2, 2),
            Effect::restrict(Objects::Target(0), Restriction::block_additional(1)),
        ]),
    )
}
