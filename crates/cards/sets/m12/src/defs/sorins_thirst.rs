use crate::ids::SORINS_THIRST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sorin's Thirst: Sorin's Thirst deals 2 damage to target creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SORINS_THIRST, "Sorin's Thirst", "{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
    )
}
