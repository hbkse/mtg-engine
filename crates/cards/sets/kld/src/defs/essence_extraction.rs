use crate::ids::ESSENCE_EXTRACTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Essence Extraction: Essence Extraction deals 3 damage to target creature and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESSENCE_EXTRACTION, "Essence Extraction", "{1}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
    )
}
