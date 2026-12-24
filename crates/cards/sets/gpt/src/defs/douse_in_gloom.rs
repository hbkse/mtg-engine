use crate::ids::DOUSE_IN_GLOOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Douse in Gloom: Douse in Gloom deals 2 damage to target creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOUSE_IN_GLOOM, "Douse in Gloom", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
    )
}
