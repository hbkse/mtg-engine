use crate::ids::WINTERS_INTERVENTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Winter's Intervention: Winter's Intervention deals 2 damage to target creature. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINTERS_INTERVENTION, "Winter's Intervention", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
    )
}
