use crate::helpers::*;
use crate::ids::SUNDERING_VITAE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sundering Vitae: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUNDERING_VITAE, "Sundering Vitae", "{2}{G}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
}
