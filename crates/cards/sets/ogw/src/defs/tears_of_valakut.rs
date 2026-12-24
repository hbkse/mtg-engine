use crate::ids::TEARS_OF_VALAKUT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tears of Valakut: This spell can't be countered.
// Tears of Valakut deals 5 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEARS_OF_VALAKUT, "Tears of Valakut", "{1}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(5, 0),
        )
}
