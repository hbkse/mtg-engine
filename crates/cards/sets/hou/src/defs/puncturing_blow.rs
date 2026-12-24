use crate::helpers::*;
use crate::ids::PUNCTURING_BLOW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Puncturing Blow: Puncturing Blow deals 5 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PUNCTURING_BLOW, "Puncturing Blow", "{2}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(5, 0)]),
    )
}
