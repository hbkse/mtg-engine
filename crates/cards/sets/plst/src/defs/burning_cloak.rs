use crate::ids::BURNING_CLOAK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Burning Cloak: Target creature gets +2/+0 until end of turn. Burning Cloak deals 2 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURNING_CLOAK, "Burning Cloak", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 2, 0), Effect::damage(2, 0)]),
    )
}
