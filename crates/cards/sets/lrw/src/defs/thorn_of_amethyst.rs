use crate::ids::THORN_OF_AMETHYST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Thorn of Amethyst: Noncreature spells cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THORN_OF_AMETHYST, "Thorn of Amethyst", "{2}").with_ability(
        Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().not_type(CardType::Creature),
            amount: 1,
        }),
    )
}
