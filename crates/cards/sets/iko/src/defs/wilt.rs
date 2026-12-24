use crate::ids::WILT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wilt: Destroy target artifact or enchantment.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILT, "Wilt", "{1}{G}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
