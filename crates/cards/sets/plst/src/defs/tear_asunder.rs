use crate::helpers::*;
use crate::ids::TEAR_ASUNDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tear Asunder: Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
// Exile target artifact or enchantment. If this spell was kicked, exile target nonland permanent instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEAR_ASUNDER, "Tear Asunder", "{1}{G}")
        .with_ability(Ability::kicker("{1}{B}"))
        .spell(
            // Rule 601.2c: kicked, it has only the nonland permanent target.
            vec![
                TargetSpec::object(artifact_or_enchantment()).unless_kicked(),
                TargetSpec::object(nonland_permanent()).if_kicked(),
            ],
            Effect::exile(Objects::EachTarget),
        )
}
