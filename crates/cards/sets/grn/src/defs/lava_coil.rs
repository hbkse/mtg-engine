use crate::helpers::*;
use crate::ids::LAVA_COIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lava Coil: Lava Coil deals 4 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAVA_COIL, "Lava Coil", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        // Ruling: the replacement applies even if no damage is dealt.
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(4, 0)]),
    )
}
