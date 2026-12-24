use crate::ids::QUIET_PURITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Enchantment;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Quiet Purity: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUIET_PURITY, "Quiet Purity", "{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
