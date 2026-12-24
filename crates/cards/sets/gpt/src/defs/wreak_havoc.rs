use crate::ids::WREAK_HAVOC;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wreak Havoc: This spell can't be countered.
// Destroy target artifact or land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WREAK_HAVOC, "Wreak Havoc", "{2}{R}{G}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
