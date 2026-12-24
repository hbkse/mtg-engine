use crate::ids::DAZZLING_REFLECTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// You gain life equal to target creature's power. The next time that creature would deal damage this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DAZZLING_REFLECTION, "Dazzling Reflection", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
            // Rules 615.8 / 120.3: its damage to anything.
            DamageShield::dealt_by(Objects::Target(0))
                .next_time()
                .effect(),
        ]),
    )
}
